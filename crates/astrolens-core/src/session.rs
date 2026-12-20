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

pub struct Discovery {
    pub root: PathBuf,
    pub folder: bool,
    pub paths: Vec<PathBuf>,
    pub index: usize,
    pub skipped: usize,
}

pub fn browse(input: &Path) -> Result<(Vec<PathBuf>, usize)> {
    let found = discover(input)?;
    Ok((found.paths, found.index))
}

fn calibration_name(path: &Path) -> bool {
    name(path)
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|part| {
            let lower = part.to_ascii_lowercase();
            let label = lower.strip_prefix("master").unwrap_or(&lower);
            matches!(
                label.trim_end_matches('s'),
                "dark" | "flat" | "darkflat" | "flatdark" | "darkframe" | "flatframe" | "flatfield"
            )
        })
}

pub fn discover(input: &Path) -> Result<Discovery> {
    let input = std::path::absolute(input)?;
    let folder = input.is_dir();
    let root = if folder {
        input.clone()
    } else {
        input
            .parent()
            .context("Caminho inválido")?
            .to_owned()
    };
    ensure!(
        !folder || !calibration_name(&root),
        "Pasta de darks ou flats ignorada"
    );
    let mut pending = vec![root.clone()];
    let mut paths = Vec::new();
    let mut skipped = 0;
    while let Some(dir) = pending.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if dir == root => return Err(e.into()),
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        for entry in entries {
            let Ok((path, kind)) = entry.and_then(|e| Ok((e.path(), e.file_type()?))) else {
                skipped += 1;
                continue;
            };
            // Do not follow directory links back to ancestors or outside the tree.
            if folder && kind.is_dir() && !calibration_name(&path) {
                pending.push(path);
            } else if kind.is_file()
                && path
                    .extension()
                    .and_then(|v| v.to_str())
                    .is_some_and(|v| {
                        matches!(v.to_ascii_lowercase().as_str(), "fit" | "fits" | "fts")
                    })
            {
                // Keep unreadable files visible so the gallery can report the read error.
                if path == input
                    || !(calibration_name(&path)
                        || crate::exposure::is_dark_or_flat(&path).unwrap_or(false))
                {
                    paths.push(path);
                }
            }
        }
    }
    if !folder && !paths.contains(&input) {
        paths.push(input.clone());
    }
    ensure!(
        !paths.is_empty(),
        "Nenhum FITS encontrado após ignorar darks e flats · {skipped} entradas inacessíveis"
    );
    paths.sort_by_cached_key(|p| {
        let relative = p.strip_prefix(&root).unwrap_or(p);
        (natural(&relative.to_string_lossy()), relative.to_path_buf())
    });
    let index = paths
        .iter()
        .position(|p| p == &input)
        .unwrap_or(0);
    Ok(Discovery {
        root,
        folder,
        paths,
        index,
        skipped,
    })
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

#[derive(Default)]
pub struct SessionReviews(BTreeMap<PathBuf, Reviews>);

impl SessionReviews {
    pub fn open(paths: &[PathBuf]) -> (Self, usize) {
        Self::load(paths, Reviews::open)
    }

    fn load(paths: &[PathBuf], open: impl Fn(&Path) -> Result<Reviews>) -> (Self, usize) {
        let mut reviews = Self::default();
        let mut errors = 0;
        for dir in paths.iter().filter_map(|p| p.parent()) {
            if !reviews.0.contains_key(dir) {
                let values = open(dir).unwrap_or_else(|_| {
                    errors += 1;
                    Reviews::default()
                });
                reviews.0.insert(dir.to_owned(), values);
            }
        }
        (reviews, errors)
    }

    pub fn state(&self, path: &Path) -> usize {
        path.parent()
            .and_then(|dir| self.0.get(dir))
            .map_or(0, |r| r.state(path))
    }

    pub fn save(&mut self, paths: &[PathBuf], rating: usize) -> Result<()> {
        ensure!(!paths.is_empty(), "Nada selecionado");
        let mut batches: BTreeMap<&Path, Vec<PathBuf>> = BTreeMap::new();
        for path in paths {
            let dir = path.parent().context("Caminho inválido")?;
            ensure!(
                self.0
                    .get(dir)
                    .is_some_and(|r| r.file.parent().is_some()),
                "Triagem indisponível em {}",
                dir.display()
            );
            batches.entry(dir).or_default().push(path.clone());
        }
        for (dir, batch) in batches {
            self.0
                .get_mut(dir)
                .context("Sessão alterada")?
                .save(&batch, rating)
                .with_context(|| {
                    format!(
                        "Falha em {}. Pastas anteriores podem ter sido salvas",
                        dir.display()
                    )
                })?;
        }
        Ok(())
    }
}

pub fn export(
    paths: &[PathBuf],
    dir: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
) -> String {
    copy_files(paths, None, dir, cancel, progress)
}

pub fn export_tree(
    paths: &[PathBuf],
    root: &Path,
    dir: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(usize),
) -> String {
    copy_files(paths, Some(root), dir, cancel, progress)
}

fn copy_files(
    paths: &[PathBuf],
    root: Option<&Path>,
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
            let relative = match root {
                Some(root) => p.strip_prefix(root)?,
                None => Path::new(p.file_name().context("Arquivo inválido")?),
            };
            let mut parent = dir.to_owned();
            for component in relative
                .parent()
                .context("Caminho inválido")?
                .components()
            {
                let std::path::Component::Normal(part) = component else {
                    anyhow::bail!("Caminho inválido")
                };
                parent.push(part);
                match fs::create_dir(&parent) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        ensure!(fs::symlink_metadata(&parent)?.is_dir(), "Destino inválido");
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            let mut tmp = NamedTempFile::new_in(&parent)?;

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

            match tmp.persist_noclobber(dir.join(relative)) {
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
    fn nested_sessions_keep_duplicate_names_independent() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        let files = ["night2/Ha/a.fit", "night10/Ha/a.fit", "z.FiTs"];
        for file in files {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, file).unwrap();
        }
        fs::write(dir.join("night2/Ha/b.txt"), "ignored").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir, dir.join("night2/loop")).unwrap();
        let (paths, _) = browse(dir).unwrap();
        assert_eq!(paths, files.map(|f| dir.join(f)));
        let config = tempfile::tempdir().unwrap();
        let load = || SessionReviews::load(&paths, |folder| Reviews::read(config.path(), folder)).0;
        let mut r = load();
        r.save(&paths, 1).unwrap();
        r.save(&paths[..1], 3).unwrap();
        let saved = load();
        assert_eq!(saved.state(&paths[0]), 3);
        assert_eq!(saved.state(&paths[1]), 1);
        let dest = tempfile::tempdir().unwrap();
        let copy = || export_tree(&paths, dir, dest.path(), &AtomicBool::new(false), |_| {});
        assert!(copy().starts_with("3 copiados"));
        assert!(copy().contains("3 existentes"));
        for f in files {
            assert_eq!(fs::read_to_string(dest.path().join(f)).unwrap(), f);
        }
        assert_eq!(browse(&dir.join("z.FiTs")).unwrap().0.len(), 1);
    }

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
