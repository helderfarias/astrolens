use crate::{Exposure, quality::Quality};
use anyhow::{Context, Result, ensure};
use image::{
    ImageEncoder, RgbaImage,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::SystemTime,
};
use tempfile::NamedTempFile;

pub struct Cached {
    pub png: PathBuf,
    pub quality: Quality,
    pub hit: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Record {
    modified: SystemTime,
    size: u64,
    checksum: [u8; 32],
    quality: Quality,
}

pub fn preview(path: &Path) -> Result<Cached> {
    let root = dirs::home_dir()
        .context("Diretório do usuário indisponível")?
        .join(".cache/astrolens/thumbnails/v1");
    load(&root, path, Exposure::preview)
}

fn load(
    root: &Path,
    path: &Path,
    generate: impl FnOnce(&Path) -> Result<(RgbaImage, Quality)>,
) -> Result<Cached> {
    let path = fs::canonicalize(path)?;
    let key = format!("{:x}", Sha256::digest(path.as_os_str().as_encoded_bytes()));
    let png = root.join(format!("{key}.png"));
    let meta = png.with_extension("json");
    let file = fs::metadata(&path)?;
    let modified = file.modified()?;
    if let Ok(bytes) = fs::read(&meta)
        && let Ok(r) = serde_json::from_slice::<Record>(&bytes)
        && r.modified == modified
        && r.size == file.len()
        && fs::metadata(&png).is_ok_and(|m| m.len() <= 256 * 1024)
        && let Ok(pixels) = fs::read(&png)
        && <[u8; 32]>::from(Sha256::digest(&pixels)) == r.checksum
    {
        return Ok(Cached {
            png,
            quality: r.quality,
            hit: true,
        });
    }

    let (mut pixels, quality) = generate(&path)?;
    let current = fs::metadata(&path)?;
    ensure!(
        current.modified()? == modified && current.len() == file.len(),
        "Arquivo alterado durante a análise"
    );
    fs::create_dir_all(root).context("Não foi possível criar o cache de miniaturas")?;

    // The display buffer is BGRA. PNG stores standard RGBA, and GPUI
    // converts it back only when the thumbnail enters the viewport.
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }

    let mut bytes = Vec::new();
    PngEncoder::new_with_quality(&mut bytes, CompressionType::Fast, FilterType::NoFilter)
        .write_image(
            &pixels,
            pixels.width(),
            pixels.height(),
            image::ExtendedColorType::Rgba8,
        )?;
    let record = Record {
        size: file.len(),
        modified,
        quality,
        checksum: Sha256::digest(&bytes).into(),
    };

    // Publish via temporary siblings; the digest detects interrupted pairs.
    let write = |dest: &Path, data: &[u8]| -> Result<()> {
        let mut tmp = NamedTempFile::new_in(root)?;
        tmp.write_all(data)?;
        tmp.persist(dest)?;
        Ok(())
    };
    write(&png, &bytes)?;
    write(&meta, &serde_json::to_vec(&record)?)?;
    Ok(Cached {
        png,
        quality,
        hit: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_repairs_and_invalidates() {
        let d = tempfile::tempdir().unwrap();
        let source = d.path().join("sample.fit");
        let root = d.path().join("cache");
        fs::write(&source, b"first").unwrap();
        let build = |_: &Path| {
            Ok((
                image::RgbaImage::from_pixel(2, 2, image::Rgba([1, 2, 3, 255])),
                Quality {
                    aligned: 5,
                    ..Default::default()
                },
            ))
        };
        let first = load(&root, &source, build).unwrap();
        assert!(!first.hit);
        assert_eq!(
            image::open(&first.png)
                .unwrap()
                .to_rgba8()
                .get_pixel(0, 0)
                .0,
            [3, 2, 1, 255]
        );
        let repeated = load(&root, &source, |_| panic!("unexpected FITS read")).unwrap();
        assert!(repeated.hit);
        assert_eq!(repeated.quality.aligned, 5);
        fs::write(&first.png, b"bad").unwrap();
        assert!(!load(&root, &source, build).unwrap().hit);
        fs::write(&source, b"replacement").unwrap();
        assert!(!load(&root, &source, build).unwrap().hit);
        assert_eq!(fs::read(&source).unwrap(), b"replacement");
    }
}
