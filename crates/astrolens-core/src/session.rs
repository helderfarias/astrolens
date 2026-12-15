use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::NamedTempFile;

pub const STATES: [&str; 4] = ["", "approved", "rejected", "favorite"];
pub const LABELS: [&str; 4] = ["Neutras", "Aprovadas", "Rejeitadas", "Favoritas"];

pub fn name(path: &Path) -> &str {
    path.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
}

fn natural(s: &str) -> String {
    let mut key = String::new();
    let mut n = String::new();

    for c in s.to_lowercase().chars().chain(['\0']) {
        if c.is_ascii_digit() {
            n.push(c);
            continue;
        }

        if !n.is_empty() {
            let a = n.trim_start_matches('0');
            key.push_str(&format!("0{:04}{a}", a.len()));
            n.clear();
        }
        key.push(c);
    }
    key
}

pub fn browse(input: &Path) -> Result<(Vec<PathBuf>, usize)> {
    let input = std::path::absolute(input)?;
    let folder = input.is_dir();
    let dir = if folder {
        input.as_path()
    } else {
        input.parent().context("Caminho inválido")?
    };
    let mut paths = vec![];

    for entry in fs::read_dir(dir)? {
        let p = entry?.path();
        if p.is_file()
            && p.extension()
                .and_then(|v| v.to_str())
                .is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "fit" | "fits" | "fts"))
        {
            paths.push(p);
        }
    }

    if !folder && !paths.contains(&input) {
        paths.push(input.clone());
    }
    ensure!(!paths.is_empty(), "Pasta sem arquivos FITS");
    paths.sort_by_cached_key(|p| (natural(name(p)), name(p).to_owned()));
    let index = paths
        .iter()
        .position(|p| p == &input)
        .unwrap_or(0);
    Ok((paths, index))
}

#[derive(Default)]
pub struct Reviews {
    file: PathBuf,
    values: BTreeMap<String, String>,
}

impl Reviews {
    pub fn open(dir: &Path) -> Result<Self> {
        Self::read(
            &dirs::config_dir()
                .context("Sem pasta de configuração")?
                .join("AstroLens/reviews"),
            dir,
        )
    }

    fn read(root: &Path, dir: &Path) -> Result<Self> {
        let file = root.join(format!(
            "{:x}.json",
            Sha256::digest(dir.to_str().context("Pasta inválida")?.as_bytes())
        ));
        let values = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self { file, values })
    }

    pub fn state(&self, p: &Path) -> usize {
        self.values
            .get(name(p))
            .and_then(|s| STATES.iter().position(|v| v == s))
            .unwrap_or(0)
    }

    pub fn save(&mut self, paths: &[PathBuf], rating: usize) -> Result<()> {
        let dir = self
            .file
            .parent()
            .context("Triagem indisponível")?;
        let mut latest = Self::read(
            dir,
            paths
                .first()
                .and_then(|p| p.parent())
                .context("Nada selecionado")?,
        )?;
        ensure!(latest.file == self.file, "Sessão alterada");

        for p in paths {
            ensure!(!name(p).is_empty(), "Nome inválido");
            if rating == 0 {
                latest.values.remove(name(p));
            } else {
                latest
                    .values
                    .insert(name(p).into(), STATES[rating].into());
            }
        }
        fs::create_dir_all(dir)?;
        let mut tmp = NamedTempFile::new_in(dir)?;
        serde_json::to_writer(&mut tmp, &latest.values)?;
        tmp.as_file().sync_all()?;
        tmp.persist(&self.file)?;
        *self = latest;
        Ok(())
    }
}

pub fn export(
    paths: &[PathBuf],
    dir: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
) -> String {
    let (mut copied, mut skipped, mut errors) = (0, 0, 0);
    let mut buf = vec![0; 4 * 1024 * 1024];
    let mut last = String::new();

    for (i, p) in paths.iter().enumerate() {
        let mut copy = || -> Result<()> {
            let mut src = fs::File::open(p)?;
            let mut tmp = NamedTempFile::new_in(dir)?;

            loop {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(());
                }

                let n = src.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                tmp.write_all(&buf[..n])?;
            }

            match tmp.persist_noclobber(dir.join(p.file_name().context("Arquivo inválido")?)) {
                Ok(_) => copied += 1,
                Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => skipped += 1,
                Err(e) => return Err(e.into()),
            }

            Ok(())
        };
        if let Err(e) = copy() {
            errors += 1;
            last = format!(" · {} · {e}", name(p));
        }

        if cancel.load(Ordering::Relaxed) {
            last = " · Cancelado".into();
            break;
        }
        progress(i + 1);
    }
    format!("{copied} copiados · {skipped} existentes · {errors} erros{last}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_and_copy() {
        let dir = tempfile::tempdir().unwrap();
        let dst = tempfile::tempdir().unwrap();

        for n in ["a10.FIT", "a2.fts", "a1.fits", "x.jpg"] {
            fs::write(dir.path().join(n), n).unwrap();
        }

        let (paths, i) = browse(&dir.path().join("a2.fts")).unwrap();
        assert_eq!((paths.len(), i), (3, 1));
        let load = || Reviews::read(dst.path(), dir.path()).unwrap();
        let file = dst.path().join(format!(
            "{:x}.json",
            Sha256::digest(dir.path().to_str().unwrap().as_bytes())
        ));
        fs::write(&file, br#"{"a10.FIT":"favorite","extra.fit":"rejected"}"#).unwrap();
        let mut r = load();
        assert_eq!(r.state(&paths[2]), 3);
        r.save(&paths, 1).unwrap();
        r.save(&paths[..1], 0).unwrap();
        assert_eq!(load().state(&paths[0]), 0);
        assert_eq!(load().state(Path::new("extra.fit")), 2);
        assert_eq!(load().state(&paths[2]), 1);
        let cancel = AtomicBool::new(true);
        export(&paths, dst.path(), &cancel, |_| {});
        assert!(!dst.path().join("a2.fts").exists());
        cancel.store(false, Ordering::Relaxed);
        fs::write(dst.path().join("a2.fts"), "original").unwrap();
        assert!(export(&paths, dst.path(), &cancel, |_| {}).starts_with("2 copiados"));
        assert_eq!(fs::read(dst.path().join("a2.fts")).unwrap(), b"original");
        assert_eq!(fs::read(dst.path().join("a10.FIT")).unwrap(), b"a10.FIT");
    }
}
