use crate::{
    Exposure,
    quality::{Quality, median},
    session::name,
    snr::{Estimate, Inputs, project},
};
use std::{collections::BTreeMap, path::Path};

#[derive(Default)]
pub struct Report {
    pub done: usize,
    pub calibration: usize,
    pub errors: Vec<String>,
    pub groups: BTreeMap<String, Group>,
}

#[derive(Default)]
pub struct Group {
    pub frames: usize,
    pub seconds: f64,
    pub missing_time: usize,
    pub used: usize,
    pub trails: usize,
    pub background_only: bool,
    pub unknown_type: usize,
    signal: f64,
    variance: f64,
    used_seconds: f64,
    pub fwhm: f64,
    pub star_count: f64,
    widths: Vec<f64>,
    stars: Vec<f64>,
}

impl Report {
    pub fn add(&mut self, path: &Path) {
        self.done += 1;
        match Exposure::open(path) {
            Ok(frame) => self.include(&frame),
            Err(err) => self
                .errors
                .push(format!("{} · {err}", name(path))),
        }
    }

    pub fn finish(&mut self) {
        for group in self.groups.values_mut() {
            group.fwhm = median(&mut group.widths);
            group.star_count = median(&mut group.stars);
        }
    }

    fn include(&mut self, f: &Exposure) {
        let key = |field: &str| {
            f.info
                .iter()
                .find(|(k, _)| k == field)
                .map(|(_, v)| v.trim())
                .unwrap_or("")
        };
        let kind = format!("{} {}", key("IMAGETYP"), key("FRAME")).to_ascii_uppercase();
        if ["DARK", "BIAS", "FLAT", "ZERO"]
            .iter()
            .any(|k| kind.contains(k))
        {
            self.calibration += 1;
            return;
        }
        let label = |k, default| {
            if key(k).is_empty() {
                default
            } else {
                key(k)
            }
        };
        let p = Inputs::from_frame(f);
        let gain = p.gain.filter(|g| *g > 0.);
        let title = format!(
            "{} · {} · {} · {} × {} {} · bin {}×{} · ganho {} · {} · {}",
            label("OBJECT", "Alvo desconhecido"),
            label("FILTER", "Filtro desconhecido"),
            label("INSTRUME", "Câmera desconhecida"),
            f.width,
            f.height,
            f.pattern.as_deref().unwrap_or("Mono"),
            label("XBINNING", "?"),
            label("YBINNING", "?"),
            label("GAIN", "?"),
            gain.map_or_else(|| "sem EGAIN".to_owned(), |v| format!("{v} e⁻/ADU")),
            label("BUNIT", "ADU presumido")
        );
        let group = self.groups.entry(title).or_default();
        group.unknown_type += usize::from(kind.trim().is_empty());
        group.record(p, Quality::inspect(f));
    }
}

impl Group {
    fn record(&mut self, p: Inputs, q: Quality) {
        self.frames += 1;
        self.trails += usize::from(q.trail());
        if q.metrics[0] > 0. {
            self.widths.push(q.metrics[0]);
        }
        self.stars.push(q.metrics[3]);
        let Some(seconds) = p.seconds.filter(|v| v.is_finite() && *v > 0.) else {
            self.missing_time += 1;
            return;
        };
        self.seconds += seconds;
        let (Some(object), Some(sky), Some(noise)) = (p.object, p.sky, p.noise) else {
            return;
        };
        // Preserve negative fluctuations instead of selecting only bright frames.
        let signal = object - sky;
        let shot = match p.gain.filter(|g| *g > 0.) {
            Some(gain) => signal.max(0.) / gain,
            None => {
                self.background_only = true;
                0.
            }
        };
        let variance = noise * noise + shot;
        if signal.is_finite() && variance.is_finite() && variance > 0. {
            self.used += 1;
            self.used_seconds += seconds;
            self.signal += signal;
            self.variance += variance;
        }
    }

    pub fn project(&self, target: f64) -> Result<Estimate, &'static str> {
        if self.used == 0 {
            return Err("Sem medidas válidas de duração, sinal e ruído.");
        }
        if self.signal <= 0. {
            return Err("O centro não supera o fundo. Verifique o enquadramento.");
        }
        let n = self.used as f64;
        let single = self.signal / (self.variance * n).sqrt();
        project(single, n, self.used_seconds / n, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_durations_and_missing_gain() {
        let mut group = Group::default();
        let mut input = Inputs {
            object: Some(110.),
            sky: Some(100.),
            noise: Some(5.),
            seconds: Some(10.),
            ..Default::default()
        };
        group.record(input, Quality::default());
        input.object = Some(98.);
        input.seconds = Some(20.);
        group.record(input, Quality::default());
        input.seconds = None;
        group.record(input, Quality::default());
        assert_eq!((group.frames, group.used, group.missing_time), (3, 2, 1));
        assert!(group.background_only);
        let e = group.project(2.).unwrap();
        assert!((e.current - 8. / 50f64.sqrt()).abs() < 1e-10);
        assert_eq!((e.extra, e.extra_seconds), (5, 75.));
        assert!(group.project(0.).is_err());
    }

    #[test]
    fn no_projection_for_empty_or_nonpositive_signal() {
        let mut g = Group::default();
        assert!(g.project(30.).is_err());
        g.record(
            Inputs {
                object: Some(5.),
                sky: Some(6.),
                noise: Some(1.),
                seconds: Some(30.),
                ..Default::default()
            },
            Quality::default(),
        );
        assert!(g.project(30.).is_err());
    }
}
