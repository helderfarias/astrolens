mod exposure;
pub use exposure::Exposure;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_scaled_fits_and_places_bottom_row_last() {
        let path = std::env::temp_dir().join(format!("astrolens-{}-test.fit", std::process::id()));
        let mut bytes = Vec::new();
        for key in [
            "SIMPLE  =                    T",
            "BITPIX  =                   16",
            "NAXIS   =                    2",
            "NAXIS1  =                    3",
            "NAXIS2  =                    2",
            "BZERO   =                32768",
            "END",
        ] {
            bytes.extend(format!("{key:<80}").as_bytes());
        }
        bytes.resize(2880, b' ');
        for n in [i16::MIN, 0, 1, 2, 3, i16::MAX] {
            bytes.extend(n.to_be_bytes())
        }
        bytes.resize(5760, 0);
        std::fs::write(&path, &bytes).unwrap();
        let frame = Exposure::open(&path).unwrap();
        assert_eq!((frame.width, frame.height), (3, 2));
        assert!(frame.cards[0].starts_with("SIMPLE"));
        assert!(frame.cards.iter().any(|s| s.starts_with("BZERO")));
        let (thumb, _) = Exposure::preview(&path).unwrap();
        assert_eq!(thumb, frame.render(true, true));
        let manual = frame.adjust(false, false, Some((32768., 32770.)), 1., 1.);
        assert_eq!(manual.get_pixel(2, 1).0, [128, 128, 128, 255]);
        assert_eq!(frame.samples, [0., 32768., 32769., 32770., 32771., 65535.]);
        let pic = frame.render(false, false);
        assert_eq!(pic.get_pixel(2, 0).0, [255; 4]);
        assert_eq!(pic.get_pixel(0, 1).0, [0, 0, 0, 255]);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let blank = format!("{:<80}", "BLANK   =                    1");
        bytes[6 * 80..7 * 80].copy_from_slice(blank.as_bytes());
        bytes[7 * 80..8 * 80].copy_from_slice(format!("{:<80}", "END").as_bytes());
        let tmp = tempfile::tempdir().unwrap();
        let named = tmp.path().join("Light[OIII].fit");
        std::fs::write(&named, &bytes).unwrap();
        let filtered = Exposure::open(&named).unwrap();
        assert!(filtered.samples[2].is_nan());
        assert_eq!(filtered.samples[1], 32768.);
        assert_eq!(filtered.raw_stats.bins.iter().sum::<usize>(), 5);
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod color_tests {
    use super::*;

    #[test]
    fn preview_preserves_bayer_region_and_fits_scale() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stars.fit");
        let mut bytes = Vec::new();
        for card in [
            "SIMPLE  =                    T",
            "BITPIX  =                    8",
            "NAXIS   =                    2",
            "NAXIS1  =                 1501",
            "NAXIS2  =                 1083",
            "BAYERPAT= 'RGGB    '",
            "XPIXSZ  =                  4.5",
            "FOCALLEN=                  900",
            "END",
        ] {
            bytes.extend(format!("{card:<80}").as_bytes());
        }
        bytes.resize(2880, b' ');
        for y in 0..1083 {
            for x in 0..1501 {
                let trail = (210..242).contains(&(x % 300)) && (10..14).contains(&(y % 220));
                bytes.push(if trail {
                    245
                } else {
                    (20 + (x * 13 + y * 7) % 17) as u8
                });
            }
        }
        bytes.resize(bytes.len().div_ceil(2880) * 2880, 0);
        std::fs::write(&path, bytes).unwrap();
        let (thumb, q) = Exposure::preview(&path).unwrap();
        assert!(thumb.width() <= 240 && thumb.height() <= 144);
        assert!(q.trail());
        let expected = crate::quality::Quality::inspect(&Exposure::open(&path).unwrap());
        assert_eq!(q.metrics, expected.metrics);
        assert_eq!((q.aligned, q.sources), (expected.aligned, expected.sources));
        assert!((q.scale - 1.031325).abs() < 1e-9);
    }
    #[test]
    fn bayer_is_bgra_and_raw_stays_monochrome() {
        let path = std::env::temp_dir().join(format!("astro-bayer-{}.fits", std::process::id()));
        let mut bytes = Vec::new();
        for card in [
            "SIMPLE  =                    T",
            "BITPIX  =                    8",
            "NAXIS   =                    2",
            "NAXIS1  =                    4",
            "NAXIS2  =                    4",
            "BAYERPAT= 'RGGB    '",
            "END",
        ] {
            bytes.extend(format!("{card:<80}").as_bytes());
        }
        bytes.resize(2880, b' ');
        bytes.extend([255u8, 100, 255, 100, 100, 0, 100, 0].repeat(2));
        bytes.resize(5760, 0);
        std::fs::write(&path, bytes).unwrap();
        let f = Exposure::open(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(f.color_stats.bins.iter().sum::<usize>(), 16);
        assert!(
            f.render(true, false)
                .pixels()
                .all(|p| p.0 == [0, 100, 255, 255])
        );
        assert!(
            f.render(false, false)
                .pixels()
                .all(|p| p[0] == p[1] && p[1] == p[2])
        );
        let green = f.render(true, true).get_pixel(1, 1).0[1];
        assert!(
            (48..=54).contains(&green),
            "fundo esperado perto de 20%, obtido {green}"
        );
    }

    #[test]
    fn local_exposure() {
        let Some(path) = std::env::var_os("ASTROLENS_SAMPLE") else {
            return;
        };
        let f = Exposure::open(std::path::Path::new(&path)).unwrap();
        let q = crate::quality::Quality::inspect(&f);
        let (thumb, scan) = Exposure::preview(std::path::Path::new(&path)).unwrap();
        assert!(thumb.width() <= 240 && thumb.height() <= 144);
        assert_eq!(scan.metrics, q.metrics);
        assert_eq!(
            (scan.scale, scan.aligned, scan.sources),
            (q.scale, q.aligned, q.sources)
        );
        eprintln!(
            "metrics {:?} aligned {} / {} scale {}",
            q.metrics, q.aligned, q.sources, q.scale
        );
        let image = f.render(true, true);
        assert_eq!(image.dimensions(), (f.width as u32, f.height as u32));
        if f.pattern.is_some() {
            assert!(image.pixels().any(|p| p[0] != p[2]))
        }
        eprintln!(
            "{}x{}, {:?}, {:?}",
            f.width, f.height, f.pattern, f.color_stats.levels
        );
    }
}
pub mod cache;
pub mod quality;
pub mod session;
