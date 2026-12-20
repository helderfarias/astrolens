use crate::{
    Exposure,
    quality::{background, median},
};

#[derive(Default, Clone, Copy)]
pub struct Inputs {
    pub object: Option<f64>,
    pub sky: Option<f64>,
    pub noise: Option<f64>,
    pub gain: Option<f64>,
    pub read: Option<f64>,
    pub bias: Option<f64>,
    pub seconds: Option<f64>,
    pub target: Option<f64>,
    pub count: Option<f64>,
    pub camera: bool,
}

pub struct Estimate {
    pub single: f64,
    pub current: f64,
    pub required: u64,
    pub extra: u64,
    pub total_seconds: f64,
    pub extra_seconds: f64,
}

impl Inputs {
    pub fn from_frame(f: &Exposure) -> Self {
        let number = |key: &str| {
            f.info
                .iter()
                .find(|(k, _)| k == key)
                .and_then(|(_, s)| s.trim().replace('D', "E").parse::<f64>().ok())
                .filter(|x| x.is_finite())
        };
        let mut center = Vec::new();
        let mut field = Vec::new();
        let step = (f.samples.len() / 65536).max(1) | 1;
        field.extend(
            f.samples
                .iter()
                .step_by(step)
                .copied()
                .filter(|v| v.is_finite()),
        );
        let (x, y) = (f.width / 2, f.height / 2);
        for row in y.saturating_sub(10)..(y + 11).min(f.height) {
            let start = row * f.width;
            center.extend(
                f.samples[start + x.saturating_sub(10)..start + (x + 11).min(f.width)]
                    .iter()
                    .copied()
                    .filter(|v| v.is_finite()),
            );
        }
        let valid = !field.is_empty();
        let (sky, noise) = background(field);
        Self {
            object: (!center.is_empty()).then(|| median(&mut center)),
            sky: valid.then_some(sky),
            noise: (noise > 0.).then_some(noise),
            seconds: number("EXPTIME").or_else(|| number("EXPOSURE")),
            gain: number("EGAIN"),
            read: number("RDNOISE").or_else(|| number("READNOIS")),
            target: Some(30.),
            count: Some(1.),
            ..Self::default()
        }
    }

    pub fn estimate(self) -> Result<Estimate, &'static str> {
        let positive = |v: Option<f64>| v.filter(|x| x.is_finite() && *x > 0.);
        let seconds =
            positive(self.seconds).ok_or("Informe a duração de uma exposição em segundos.")?;
        let target = positive(self.target).ok_or("Informe uma meta de SNR positiva.")?;
        let count = positive(self.count)
            .filter(|n| n.fract() == 0. && *n <= 1e12)
            .ok_or("Informe um número inteiro positivo de exposições.")?;
        let sky = self.sky.ok_or("Informe o fundo do céu.")?;
        let signal = self
            .object
            .ok_or("Informe o sinal do alvo com o céu.")?
            - sky;
        if signal <= 0. {
            return Err("O alvo precisa superar o fundo. Ajuste os valores em ADU.");
        }
        let gain = positive(self.gain).ok_or("Informe o ganho em elétrons por ADU.")?;
        let variance = if self.camera {
            let bias = self
                .bias
                .filter(|b| *b <= sky)
                .ok_or("Informe o bias em ADU, até o nível do céu.")?;
            let read = self
                .read
                .filter(|r| *r >= 0.)
                .ok_or("Informe o ruído de leitura em elétrons.")?;
            // Raw sky already includes dark current and bias.
            (sky - bias) * gain + read * read
        } else {
            (positive(self.noise).ok_or("Informe o desvio do fundo em ADU.")? * gain).powi(2)
        };
        let electrons = signal * gain;
        let single = electrons / (electrons + variance).sqrt();
        project(single, count, seconds, target)
    }
}

pub(crate) fn project(
    single: f64,
    count: f64,
    seconds: f64,
    target: f64,
) -> Result<Estimate, &'static str> {
    if !target.is_finite() || target <= 0. {
        return Err("Meta de SNR inválida.");
    }
    let needed = (target / single).powi(2).ceil().max(1.);
    if !single.is_finite()
        || single <= 0.
        || needed > 1e12
        || !(needed * seconds).is_finite()
        || !(single * count.sqrt()).is_finite()
    {
        return Err("Valores fora da faixa de cálculo.");
    }
    let required = needed as u64;
    let extra = required.saturating_sub(count as u64);
    Ok(Estimate {
        single,
        current: single * count.sqrt(),
        required,
        extra,
        total_seconds: needed * seconds,
        extra_seconds: extra as f64 * seconds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_frames() {
        let mut p = Inputs {
            object: Some(112.),
            sky: Some(100.),
            noise: Some(5.),
            gain: Some(1.),
            seconds: Some(15.),
            count: Some(4.),
            target: Some(5.),
            ..Inputs::default()
        };
        let e = p.estimate().unwrap();
        assert_eq!(e.current, 2. * e.single);
        assert_eq!((e.required, e.extra, e.extra_seconds), (7, 3, 45.));
        p.camera = true;
        assert!(p.estimate().is_err());
        p.bias = Some(79.);
        p.read = Some(2.);
        p.count = Some(10.);
        let raw = p.estimate().unwrap();
        assert_eq!(raw.single, e.single);
        assert_eq!(raw.extra, 0);
        p.object = p.sky;
        assert!(p.estimate().is_err());
    }
}
