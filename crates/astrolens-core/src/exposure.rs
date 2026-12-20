use crate::quality::Quality;
use anyhow::{Result, bail, ensure};
use fitsio::{FitsFile, hdu::HduInfo};
use image::RgbaImage;
use rayon::prelude::*;
use std::path::Path;

pub struct Exposure {
    pub width: usize,
    pub height: usize,
    pub samples: Vec<f64>,
    pub pattern: Option<String>,
    pub cards: Vec<String>,
    pub rgb: Option<[[usize; 64]; 3]>,
    pub info: Vec<(String, String)>,
    pub color_stats: Stats,
    pub raw_stats: Stats,
    pub range: (f64, f64),

    mosaic: Option<[usize; 4]>,
    offset: [f64; 3],
}

#[derive(Clone)]
pub struct Stats {
    pub bins: [usize; 64],
    pub levels: (f64, f64),
    gain: f64,
}

impl Stats {
    fn from_values(mut values: Vec<f64>, range: (f64, f64)) -> Self {
        values.sort_unstable_by(f64::total_cmp);
        let n = values.len();
        let mut levels = (values[n / 200], values[n * 999 / 1000]);
        if levels.0 >= levels.1 {
            levels = range;
        }

        let (lo, hi) = levels;
        let sky = values[n / 2];

        // Keep the endpoints fixed and place the median near 20 percent.
        let gain = if sky > lo && sky < hi {
            (0.25 * (hi - sky) / (sky - lo)).clamp(0.1, 8.)
        } else {
            1.
        };
        let mut bins = [0; 64];

        for v in values {
            let index = if hi > lo {
                ((v - lo) / (hi - lo) * 63.).clamp(0., 63.) as usize
            } else {
                32
            };
            bins[index] += 1;
        }
        Self { bins, levels, gain }
    }
}

impl Exposure {
    pub fn open(path: &Path) -> Result<Self> {
        Self::load(path, None)
    }

    pub fn preview(path: &Path) -> Result<(RgbaImage, Quality)> {
        let mut q = Quality::default();
        let small = Self::load(path, Some(&mut q))?;
        let pixels = small.render(true, true);
        let scale = (small.width as f64 / 240.).max(small.height as f64 / 144.);
        if scale <= 1. {
            return Ok((pixels, q));
        }

        let dim = |n: usize| ((n as f64 / scale).round() as u32).max(1);
        Ok((
            image::imageops::thumbnail(&pixels, dim(small.width), dim(small.height)),
            q,
        ))
    }

    fn load(path: &Path, scan: Option<&mut Quality>) -> Result<Self> {
        let path = std::fs::canonicalize(path)?;
        ensure!(path.is_file(), "Escolha um arquivo FITS local");
        let name = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Caminho inválido"))?;
        let mut file = open_disk(name)?;

        for i in 0..file.num_hdus()? {
            let hdu = file.hdu(i)?;
            let HduInfo::ImageInfo { ref shape, .. } = hdu.info else {
                continue;
            };
            let &[height, width] = shape.as_slice() else {
                continue;
            };
            if width == 0 || height == 0 {
                continue;
            }
            ensure!(
                width <= 16384 && height <= 16384 && width * height <= 48_000_000,
                "Imagem maior que o limite da prévia"
            );

            let pattern = hdu
                .read_key::<String>(&mut file, "BAYERPAT")
                .ok()
                .map(|s| s.trim().to_uppercase())
                .filter(|s| matches!(s.as_str(), "RGGB" | "BGGR" | "GBRG" | "GRBG"));
            let mut parity = |k| {
                hdu.read_key::<i64>(&mut file, k)
                    .unwrap_or(0)
                    .rem_euclid(2) as usize
            };
            let phase = parity("XBAYROFF") + 2 * parity("YBAYROFF");
            let mosaic = pattern.as_ref().map(|s| {
                std::array::from_fn(|i| match s.as_bytes()[i ^ phase] {
                    b'R' => 0,
                    b'G' => 1,
                    _ => 2,
                })
            });
            let mut info = vec![("HDU".to_string(), i.to_string())];

            for k in [
                "OBJECT", "FILTER", "EXPTIME", "EXPOSURE", "EGAIN", "RDNOISE", "READNOIS", "GAIN",
                "CCD-TEMP", "INSTRUME", "FOCALLEN", "XPIXSZ", "IMAGETYP", "FRAME", "XBINNING",
                "YBINNING", "BUNIT",
            ] {
                if let Ok(v) = hdu.read_key::<String>(&mut file, k) {
                    info.push((k.to_string(), v))
                }
            }

            let (width, height, samples, cards) = if let Some(q) = scan {
                // Keep the original central pixels plus the one-pixel Bayer halo.
                let x = width.saturating_sub(1024) / 2;
                let y = height.saturating_sub(1024) / 2;
                let extra = usize::from(pattern.is_some());
                let w = width.min(1024 + extra);
                let h = height.min(1024 + extra);
                let center = subset(&mut file, x, y, w, h, 1)?;
                *q = Quality::region(&center, w, h, pattern.is_some(), &info);
                drop(center);

                // An odd sampling stride preserves the four Bayer phases.
                // Average several samples per thumbnail pixel after debayering.
                let step = width.div_ceil(720).max(height.div_ceil(432)) | 1;
                let pixels = subset(&mut file, 0, 0, width, height, step)?;
                (
                    width.div_ceil(step),
                    height.div_ceil(step),
                    pixels,
                    Vec::new(),
                )
            } else {
                (
                    width,
                    height,
                    read_samples(&mut file, width * height)?,
                    header(&mut file)?,
                )
            };
            let mut channels: [Vec<f64>; 3] = Default::default();
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;

            // An odd stride samples both Bayer phases on even-width sensors.
            let stride = (samples.len() / 200000) | 1;

            for (i, &v) in samples.iter().enumerate() {
                if !v.is_finite() {
                    continue;
                }
                lo = lo.min(v);
                hi = hi.max(v);
                if i % stride == 0 {
                    let c = mosaic.map_or(1, |m| m[(i % width) % 2 + 2 * ((i / width) % 2)]);
                    channels[c].push(v);
                }
            }
            ensure!(lo.is_finite(), "Sem pixels válidos");
            if channels.iter().all(Vec::is_empty) {
                channels[1].extend([lo, hi]);
            }

            for ch in &mut channels {
                ch.sort_unstable_by(f64::total_cmp)
            }

            let med = channels
                .each_ref()
                .map(|ch| ch.get(ch.len() / 2).copied());
            let mut offset = [0.; 3];
            let raw_stats =
                Stats::from_values(channels.iter().flatten().copied().collect(), (lo, hi));
            let mut values = Vec::new();

            for (c, ch) in channels.iter().enumerate() {
                if let (Some(mid), Some(green)) = (med[c], med[1])
                    && ch.first() != ch.last()
                {
                    offset[c] = mid - green
                }
                values.extend(ch.iter().map(|v| v - offset[c]));
            }

            let color_stats = if mosaic.is_some() {
                Stats::from_values(values, (lo, hi))
            } else {
                raw_stats.clone()
            };
            let rgb = mosaic.map(|_| [[0; 64]; 3]).map(|mut bins| {
                let (lo, hi) = color_stats.levels;

                for c in 0..3 {
                    for v in &channels[c] {
                        let bin = if hi > lo {
                            ((v - offset[c] - lo) * 63. / (hi - lo)).clamp(0., 63.) as usize
                        } else {
                            32
                        };
                        bins[c][bin] += 1;
                    }
                }
                bins
            });
            return Ok(Self {
                cards,
                rgb,
                width,
                height,
                samples,
                pattern,
                info,
                raw_stats,
                color_stats,
                range: (lo, hi),

                mosaic,
                offset,
            });
        }
        bail!("Nenhuma imagem FITS 2D encontrada")
    }

    // GPUI uploads BGRA textures. Keep the scientific samples in FITS row order.
    pub fn render(&self, color: bool, stretch: bool) -> RgbaImage {
        self.adjust(color, stretch, None, 1., 1.)
    }

    pub fn adjust(
        &self,
        color: bool,
        stretch: bool,
        levels: Option<(f64, f64)>,
        brightness: f64,
        contrast: f64,
    ) -> RgbaImage {
        self.display(color, stretch, levels, brightness, contrast, false)
    }

    pub fn display(
        &self,
        color: bool,
        stretch: bool,
        levels: Option<(f64, f64)>,
        brightness: f64,
        contrast: f64,
        half: bool,
    ) -> RgbaImage {
        let bin = if half && self.width.max(self.height) > 2048 {
            2
        } else {
            1
        };
        let stats = if color {
            &self.color_stats
        } else {
            &self.raw_stats
        };
        let (lo, hi) = levels.unwrap_or(if stretch {
            stats.levels
        } else {
            self.range
        });
        let width = self.width.div_ceil(bin);
        let mut img = RgbaImage::new(width as u32, self.height.div_ceil(bin) as u32);
        let tone = |v: f64| {
            if hi <= lo {
                return 128;
            }

            let z = ((v - lo) / (hi - lo)).clamp(0., 1.);
            let z = if stretch {
                stats.gain * z / (1. + (stats.gain - 1.) * z)
            } else {
                z
            };
            (255. * (brightness * z.powf(1. / contrast)).clamp(0., 1.)).round() as u8
        };
        img.par_chunks_mut(4 * width)
            .enumerate()
            .for_each(|(row, line)| {
                let y = self.height - row * bin - 1;

                for (x, p) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let x = x * bin;
                    if bin == 2 && x + 1 < self.width && y > 0 {
                        let i = (y - 1) * self.width + x;
                        let values = [
                            self.samples[i],
                            self.samples[i + 1],
                            self.samples[i + self.width],
                            self.samples[i + self.width + 1],
                        ];
                        if values.iter().all(|v| v.is_finite()) {
                            p[3] = 255;
                            if let Some(m) = self.mosaic.filter(|_| color) {
                                let mut channels = [0.; 3];

                                for (k, v) in values.into_iter().enumerate() {
                                    channels[m[k ^ (((y - 1) % 2) * 2)]] += v;
                                }
                                channels[1] *= 0.5;

                                for c in 0..3 {
                                    p[2 - c] = tone(
                                        channels[c]
                                            - if stretch {
                                                self.offset[c]
                                            } else {
                                                0.
                                            },
                                    );
                                }
                            } else {
                                p[..3].fill(tone(values.iter().sum::<f64>() * 0.25));
                            }
                            continue;
                        }
                    }

                    let v = self.samples[y * self.width + x];
                    if !v.is_finite() {
                        continue;
                    }
                    p[3] = 255;
                    if let Some(m) = self.mosaic.filter(|_| color) {
                        let own = m[x % 2 + 2 * (y % 2)];
                        let mut sum = [0.; 3];
                        let mut count = [0u8; 3];

                        for j in y.saturating_sub(1)..=(y + 1).min(self.height - 1) {
                            for i in x.saturating_sub(1)..=(x + 1).min(self.width - 1) {
                                let c = m[i % 2 + 2 * (j % 2)];
                                let a = self.samples[j * self.width + i];
                                if c != own && a.is_finite() {
                                    sum[c] += a;
                                    count[c] += 1
                                }
                            }
                        }

                        for c in 0..3 {
                            let a = if count[c] == 0 {
                                v
                            } else {
                                sum[c] / f64::from(count[c])
                            };
                            p[2 - c] = tone(
                                a - if stretch {
                                    self.offset[c]
                                } else {
                                    0.
                                },
                            );
                        }
                    } else {
                        p[..3].fill(tone(v))
                    }
                }
            });
        img
    }
}

fn header(file: &mut FitsFile) -> Result<Vec<String>> {
    let (mut n, mut free, mut status) = (0, 0, 0);

    // SAFETY: CFITSIO borrows the selected HDU for each call. FLEN_CARD is 81
    // including the terminating NUL, and no raw pointer escapes this function.
    unsafe {
        fitsio::sys::ffghsp(file.as_raw(), &mut n, &mut free, &mut status);
    }
    ensure!(
        status == 0 && (0..=100000).contains(&n),
        "Cabeçalho inválido"
    );
    let mut cards = Vec::new();

    for i in 1..=n {
        let mut buf = [0u8; 81];
        unsafe {
            fitsio::sys::ffgrec(file.as_raw(), i, buf.as_mut_ptr().cast(), &mut status);
        }
        ensure!(status == 0, "Cartão FITS inválido");
        cards.push(
            String::from_utf8_lossy(&buf)
                .trim_end_matches('\0')
                .trim_end()
                .into(),
        );
    }

    Ok(cards)
}

// Use the literal disk path so brackets never trigger CFITSIO filters.
/// Inspect only the primary header and the first usable image, without decoding pixels.
pub(crate) fn is_dark_or_flat(path: &Path) -> Result<bool> {
    let mut file = open_disk(
        path.to_str()
            .ok_or_else(|| anyhow::anyhow!("Caminho inválido"))?,
    )?;
    for i in 0..file.num_hdus()? {
        let hdu = file.hdu(i)?;
        let image = matches!(&hdu.info,HduInfo::ImageInfo{shape,..} if shape.len()==2 && !shape.contains(&0));
        if i != 0 && !image {
            continue;
        }
        for key in ["IMAGETYP", "FRAME", "IMAGETYPE", "OBSTYPE"] {
            if let Ok(value) = hdu.read_key::<String>(&mut file, key) {
                let value = value.to_ascii_uppercase();
                if value.contains("DARK") || value.contains("FLAT") {
                    return Ok(true);
                }
            }
        }
        if image {
            break;
        }
    }
    Ok(false)
}

fn open_disk(name: &str) -> Result<FitsFile> {
    let path = std::ffi::CString::new(name)?;
    let mut ptr = std::ptr::null_mut();
    let mut status = 0;

    // SAFETY: the CString is live for the call. Only a successful read-only
    // open transfers ownership to FitsFile. Close the handle on conversion error.
    unsafe {
        fitsio::sys::ffdkopn(&mut ptr, path.as_ptr(), 0, &mut status);
        fitsio::errors::check_status(status)?;
        ensure!(!ptr.is_null(), "Arquivo inválido");

        match FitsFile::from_raw(ptr, fitsio::FileOpenMode::READONLY) {
            Ok(f) => Ok(f),
            Err(e) => {
                fitsio::sys::ffclos(ptr, &mut status);
                Err(e.into())
            }
        }
    }
}

fn read_samples(file: &mut FitsFile, n: usize) -> Result<Vec<f64>> {
    let mut values = vec![0.; n];
    let (mut any, mut status) = (0, 0);

    // SAFETY: the caller has checked the dimensions. The output buffer holds
    // exactly n doubles. Preserve BSCALE/BZERO and map undefined pixels to NaN.
    unsafe {
        fitsio::sys::ffgpvd(
            file.as_raw(),
            1,
            1,
            n.try_into()?,
            f64::NAN,
            values.as_mut_ptr(),
            &mut any,
            &mut status,
        );
    }
    fitsio::errors::check_status(status)?;
    Ok(values)
}

// Only called for checked, nonempty, two-dimensional image HDUs.
fn subset(
    file: &mut FitsFile,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    step: usize,
) -> Result<Vec<f64>> {
    let mut first = [(x + 1).try_into()?, (y + 1).try_into()?];
    let mut last = [(x + w).try_into()?, (y + h).try_into()?];
    let mut stride = [step.try_into()?; 2];
    let mut values = vec![0f64; w.div_ceil(step) * h.div_ceil(step)];
    let (mut any, mut status, mut null) = (0, 0, f64::NAN);

    // SAFETY: CFITSIO uses one-based inclusive corners. The output has exactly
    // ceil(w / step) * ceil(h / step) doubles, and both axes have positive strides.
    unsafe {
        fitsio::sys::ffgsv(
            file.as_raw(),
            fitsio::sys::TDOUBLE as i32,
            first.as_mut_ptr(),
            last.as_mut_ptr(),
            stride.as_mut_ptr(),
            std::ptr::from_mut(&mut null).cast(),
            values.as_mut_ptr().cast(),
            &mut any,
            &mut status,
        );
    }
    fitsio::errors::check_status(status)?;
    Ok(values)
}
