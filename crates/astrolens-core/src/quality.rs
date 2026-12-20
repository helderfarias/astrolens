use crate::Exposure;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Quality {
    pub aligned: usize,
    pub sources: usize,
    pub scale: f64,
    // FWHM, eccentricity, SNR, stars, background and noise.
    pub metrics: [f64; 6],
}

impl Quality {
    pub fn trail(self) -> bool {
        self.aligned >= 3 && self.aligned * 3 >= self.sources
    }

    pub fn inspect(f: &Exposure) -> Self {
        Self::region(&f.samples, f.width, f.height, f.pattern.is_some(), &f.info)
    }

    pub(crate) fn region(
        samples: &[f64],
        width: usize,
        height: usize,
        bayer: bool,
        info: &[(String, String)],
    ) -> Self {
        let (w, h) = (width.min(1024), height.min(1024));
        let mut data = Vec::with_capacity(w * h);

        for y in 0..h {
            for x in 0..w {
                let (a, b) = (x + (width - w) / 2, y + (height - h) / 2);
                let i = b * width + a;
                data.push(if !bayer {
                    samples[i]
                } else if a + 1 < width && b + 1 < height {
                    (samples[i] + samples[i + 1] + samples[i + width] + samples[i + width + 1]) / 4.
                } else {
                    f64::NAN
                });
            }
        }

        let mut q = measure(w, h, &data);
        let key = |name: &str| {
            info.iter()
                .find(|(k, _)| k == name)
                .and_then(|(_, s)| s.trim().parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v > 0.)
        };
        if let (Some(p), Some(mm)) = (key("XPIXSZ"), key("FOCALLEN")) {
            q.scale = p / mm * 206.265;
        }
        q
    }
}

pub fn limits(mut values: Vec<f64>) -> (f64, f64) {
    values.retain(|x| x.is_finite() && *x > 0.);
    let n = values.len();
    if n == 0 {
        return (0., 0.);
    }

    let mid = |v: &mut [f64]| {
        v.sort_unstable_by(f64::total_cmp);
        (v[(n - 1) / 2] + v[n / 2]) / 2.
    };
    let center = mid(&mut values);
    if n < 5 {
        return (center, 0.);
    }

    for x in &mut values {
        *x = (*x - center).abs();
    }

    let mad = mid(&mut values);
    (
        center,
        if mad == 0. {
            center * 1.2
        } else {
            center + 3. * 1.4826 * mad
        },
    )
}

pub(crate) fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.;
    }
    *v.select_nth_unstable_by(v.len() / 2, f64::total_cmp)
        .1
}

pub(crate) fn background(mut v: Vec<f64>) -> (f64, f64) {
    let sky = median(&mut v);

    for a in &mut v {
        *a = (*a - sky).abs();
    }
    (sky, 1.4826 * median(&mut v))
}

#[derive(Default)]
struct Moments {
    sum: f64,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
}

impl Moments {
    fn add(&mut self, x: f64, y: f64, a: f64) {
        self.sum += a;
        self.x += a * x;
        self.y += a * y;
        self.xx += a * x * x;
        self.yy += a * y * y;
        self.xy += a * x * y;
    }

    fn axes(&self) -> (f64, f64, f64) {
        let (x, y) = (self.x / self.sum, self.y / self.sum);
        let (xx, yy, xy) = (
            self.xx / self.sum - x * x,
            self.yy / self.sum - y * y,
            self.xy / self.sum - x * y,
        );
        let delta = (xx - yy).hypot(2. * xy);
        (
            (xx + yy + delta) / 2.,
            (xx + yy - delta) / 2.,
            (2. * xy).atan2(xx - yy),
        )
    }
}

fn measure(w: usize, h: usize, d: &[f64]) -> Quality {
    let (sky, noise) = background(
        d.iter()
            .step_by(17)
            .copied()
            .filter(|a| a.is_finite())
            .collect(),
    );
    let (aligned, sources) = trails(w, h, d);
    let mut widths = vec![];
    let mut shapes = vec![];
    let mut peaks = vec![];
    if noise > 0. {
        for y in 6..h.saturating_sub(6) {
            'candidate: for x in 6..w.saturating_sub(6) {
                let i = y * w + x;
                let peak = d[i];
                if !peak.is_finite() || peak < sky + 7. * noise {
                    continue;
                }

                for j in [
                    i - w - 1,
                    i - w,
                    i - w + 1,
                    i - 1,
                    i + 1,
                    i + w - 1,
                    i + w,
                    i + w + 1,
                ] {
                    if d[j] > peak || j < i && d[j] == peak {
                        continue 'candidate;
                    }
                }

                let mut ring = Vec::with_capacity(48);

                for b in y - 6..=y + 6 {
                    for a in x - 6..=x + 6 {
                        if a.abs_diff(x) == 6 || b.abs_diff(y) == 6 {
                            let v = d[b * w + a];
                            if !v.is_finite() {
                                continue 'candidate;
                            }
                            ring.push(v);
                        }
                    }
                }

                let local = median(&mut ring);
                if peak - local < 7. * noise {
                    continue;
                }

                let mut m = Moments::default();

                for b in y - 5..=y + 5 {
                    for a in x - 5..=x + 5 {
                        let v = d[b * w + a] - local;
                        if v.is_finite() && v >= 2. * noise {
                            m.add(a as f64 - x as f64, b as f64 - y as f64, v);
                        }
                    }
                }

                if m.x.hypot(m.y) > 1.5 * m.sum {
                    continue;
                }

                let (major, minor, _) = m.axes();
                if minor < 0.3 || major > 10. {
                    continue;
                }
                widths.push(2.35482 * ((major + minor) / 2.).sqrt());
                shapes.push((1. - minor / major).sqrt());
                peaks.push((peak - local) / noise);
            }
        }
    }
    Quality {
        aligned,
        sources,
        scale: 0.,
        metrics: [
            median(&mut widths),
            median(&mut shapes),
            median(&mut peaks),
            widths.len() as f64,
            sky,
            noise,
        ],
    }
}

// Count coherent orientations independently of the 13-pixel star window.
fn trails(w: usize, h: usize, d: &[f64]) -> (usize, usize) {
    let mut mask = vec![false; d.len()];

    for top in (0..h).step_by(64) {
        for left in (0..w).step_by(64) {
            let rows = top..h.min(top + 64);
            let cols = left..w.min(left + 64);
            let mut samples = vec![];

            for y in rows.clone().step_by(4) {
                for x in cols.clone().step_by(4) {
                    let v = d[y * w + x];
                    if v.is_finite() {
                        samples.push(v);
                    }
                }
            }

            if samples.len() < 16 {
                continue;
            }

            let (sky, noise) = background(samples);

            for y in rows {
                for x in cols.clone() {
                    let i = y * w + x;
                    mask[i] = d[i].is_finite() && d[i] > sky + 4.5 * noise;
                }
            }
        }
    }

    let mut votes = [0; 36];
    let mut sources = 0;
    let mut stack = vec![];

    for start in 0..mask.len() {
        if !std::mem::take(&mut mask[start]) {
            continue;
        }
        stack.push(start);
        let mut edge = false;
        let mut m = Moments::default();

        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            edge |= x == 0 || x + 1 == w || y == 0 || y + 1 == h;
            m.add(x as f64, y as f64, 1.);

            for b in y.saturating_sub(1)..=h.min(y + 2) - 1 {
                for a in x.saturating_sub(1)..=w.min(x + 2) - 1 {
                    if std::mem::take(&mut mask[b * w + a]) {
                        stack.push(b * w + a);
                    }
                }
            }
        }

        if edge || !(12.0..=3000.).contains(&m.sum) {
            continue;
        }

        let (major, minor, angle) = m.axes();
        if !(0.24..=30.).contains(&minor) {
            continue;
        }
        sources += 1;
        if major >= 4. && major >= 2.1 * minor {
            let bin = (angle.to_degrees() / 10.).round() as i32 + 36;

            for i in bin - 3..=bin + 3 {
                votes[i as usize % 36] += 1;
            }
        }
    }
    (*votes.iter().max().unwrap(), sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_trails() {
        let mut values = vec![0.; 128 * 128];

        for y in [12, 42, 72] {
            for row in y..y + 3 {
                values[row * 128 + 10..row * 128 + 30].fill(100.);
            }
        }

        let q = measure(128, 128, &values);
        assert!(q.trail());
        assert_eq!(q.aligned, 3);
        assert!(!measure(128, 128, &vec![1.; 128 * 128]).trail());
    }

    #[test]
    fn gaussian_stars_have_measurable_width() {
        let mut data = vec![0.; 128 * 128];

        for (i, v) in data.iter_mut().enumerate() {
            let x = (i % 32) as f64 - 16.;
            let y = (i / 128 % 32) as f64 - 16.;
            *v = 100. + (i * 17 % 11) as f64 + 2000. * (-(x * x + y * y) / (2. * 1.5 * 1.5)).exp();
        }

        let q = measure(128, 128, &data);
        assert!(!q.trail());
        assert_eq!(q.metrics[3], 16.);
        assert!((q.metrics[0] - 2.35482 * 1.5).abs() < 0.15);
    }

    #[test]
    fn robust_limit() {
        assert_eq!(limits(vec![0., 1., 2., 3., 4.]), (2.5, 0.));
        assert_eq!(limits(vec![3., 3., 3., 3., 9.]), (3., 3. * 1.2));
    }
}
