use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Parameter {
    Object,
    Sky,
    Noise,
    Gain,
    Read,
    Bias,
    Seconds,
    Target,
    Count,
}

impl Parameter {
    pub(super) fn value(self, p: &mut Inputs) -> &mut Option<f64> {
        match self {
            Self::Object => &mut p.object,
            Self::Sky => &mut p.sky,
            Self::Noise => &mut p.noise,
            Self::Gain => &mut p.gain,
            Self::Read => &mut p.read,
            Self::Bias => &mut p.bias,
            Self::Seconds => &mut p.seconds,
            Self::Target => &mut p.target,
            Self::Count => &mut p.count,
        }
    }
}

impl Viewer {
    pub(super) fn planner(&self, mut body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        use Parameter::*;
        let p = self.plan;
        let field = |key: Parameter, id, title: &str| {
            let mut inputs = p;
            let value = *key.value(&mut inputs);
            self.field(
                cx,
                id,
                Field::Plan(key),
                title,
                value.map_or_else(
                    || "—".into(),
                    |v| {
                        format!("{v:.6}")
                            .trim_end_matches('0')
                            .trim_end_matches('.')
                            .to_owned()
                    },
                ),
            )
        };
        let hint = "Medianas do centro (até 21 × 21 px) e do quadro. Clique para editar e confirme com Enter.";
        let mode = |id, title, camera| {
            btn(cx, id, title, p.camera == camera, move |v, _| {
                v.plan.camera = camera;
                v.edit = None;
                v.modal_error.clear();
            })
        };
        body = body
            .child(heading("Exposição individual · FITS linear em ADU"))
            .child(hint)
            .child(
                row()
                    .child(field(Object, "object", "Alvo + céu"))
                    .child(field(Sky, "sky", "Fundo")),
            )
            .child(
                row()
                    .child(field(Seconds, "seconds", "Exposição (s)"))
                    .child(field(Gain, "gain", "Ganho (e⁻/ADU)")),
            )
            .child(
                row()
                    .child(mode("measured", "Ruído medido", false))
                    .child(mode("camera", "Câmera · FITS bruto", true)),
            );

        body = if p.camera {
            let hint =
                "O fundo bruto inclui a corrente de escuro. Use o bias da mesma configuração.";
            body.child(
                row()
                    .child(field(Read, "read", "Leitura (e⁻)"))
                    .child(field(Bias, "bias", "Bias (ADU)")),
            )
            .child(hint)
        } else {
            let hint =
                "Ruído por MAD. Gradientes, Bayer e objetos extensos podem distorcer a estimativa.";
            body.child(row().child(field(Noise, "noise", "Desvio do fundo (ADU)")))
                .child(hint)
        };
        body = body
            .child(heading("Integração · exposições iguais e independentes"))
            .child(
                row()
                    .child(field(Count, "count", "Já obtidas"))
                    .child(field(Target, "target", "SNR desejado")),
            );
        if self.edit.is_some() {
            return body.child("Pressione Enter para recalcular.");
        }
        match p.estimate() {
            Err(msg) => body.child(div().text_color(rgb(0xffb270)).child(msg)),
            Ok(e) => body.child(
                col()
                    .flex_shrink_0()
                    .bg(rgb(PANEL))
                    .rounded_md()
                    .p_3()
                    .child(heading(format!(
                        "SNR por exposição  {:.2}     ·     SNR atual  {:.2}",
                        e.single, e.current
                    )))
                    .child(format!(
                        "Total para a meta   {} exposições  ·  {:.2} min",
                        e.required,
                        e.total_seconds / 60.
                    ))
                    .child(if e.extra == 0 {
                        "Meta atingida".to_string()
                    } else {
                        format!(
                            "Faltam   {} exposições  ·  {:.2} min",
                            e.extra,
                            e.extra_seconds / 60.
                        )
                    })
                    .child(projection(e.single, e.required)),
            ),
        }
    }
}

fn projection(single: f64, required: u64) -> Div {
    let mut chart = col();
    let points = required.min(5);
    for i in 1..=points {
        let frames = (required * i).div_ceil(points);
        let snr = single * (frames as f64).sqrt();
        let fraction = (frames as f32 / required as f32).sqrt();
        chart = chart.child(
            row()
                .child(div().w(px(132.)).child(format!("{frames} ×")))
                .child(
                    div().flex_1().child(
                        div()
                            .bg(rgb(CYAN))
                            .rounded_md()
                            .h(px(5.))
                            .w(relative(fraction)),
                    ),
                )
                .child(div().w(px(98.)).child(format!("SNR {snr:.2}"))),
        );
    }
    chart
}
