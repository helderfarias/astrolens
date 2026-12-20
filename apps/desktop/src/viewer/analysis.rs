use super::*;
use astrolens_core::analysis::{Group, Report};

#[derive(Default)]
pub(super) struct Analysis {
    // Dropping the task on dismissal cancels the loop after the active read.
    task: Option<Task<()>>,
    done: usize,
    pub(super) report: Option<Report>,
    pub(super) goal: f64,
}

impl Viewer {
    pub(super) fn analyze(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<_> = self
            .session
            .items
            .iter()
            .map(|item| item.path.clone())
            .collect();
        let generation = self.generation;
        self.analysis = Analysis {
            goal: 30.,
            ..Default::default()
        };
        self.analysis.task = Some(cx.spawn(async move |this, cx| {
            let mut report = Report::default();
            for path in paths {
                report = cx
                    .background_executor()
                    .spawn(async move {
                        report.add(&path);
                        report
                    })
                    .await;
                let active = this
                    .update(cx, |v, cx| {
                        if v.generation != generation || v.modal != Some(Modal::Analysis) {
                            return false;
                        }
                        v.analysis.done = report.done;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !active {
                    return;
                }
            }
            report.finish();
            let _ = this.update(cx, |v, cx| {
                if v.generation == generation && v.modal == Some(Modal::Analysis) {
                    v.analysis.report = Some(report);
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn analysis_content(
        &self,
        mut body: Stateful<Div>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let state = &self.analysis;
        let total = self.session.items.len();
        let Some(report) = &state.report else {
            let progress = state.done as f32 / total.max(1) as f32;
            return body
                .child(heading(format!("Lendo FITS   {} / {total}", state.done)))
                .child(
                    div()
                        .bg(rgb(PANEL))
                        .h(px(6.))
                        .child(div().h_full().bg(rgb(CYAN)).w(relative(progress))),
                )
                .child("A análise inclui toda a sessão. Feche para interromper.");
        };
        let seconds: f64 = report.groups.values().map(|g| g.seconds).sum();
        let frames = total - report.calibration - report.errors.len();
        let summary = format!(
            "{total} arquivos  ·  {frames} imagens  ·  {} de calibração  ·  {} falhas",
            report.calibration,
            report.errors.len()
        );
        body = body.child(heading(summary)).child(
            row()
                .child(label(format!("Tempo conhecido   {:.2} min", seconds / 60.)))
                .child(self.field(
                    cx,
                    "goal",
                    Field::Goal,
                    "Meta de SNR",
                    state.goal.to_string(),
                )),
        );
        let note = "Inclui todas as classificações, até as rejeitadas. Clique na meta e confirme com Enter. Confira se os campos desconhecidos pertencem à mesma série.";
        body = body.child(note);
        for (title, group) in &report.groups {
            body = body.child(group_card(title, group, state.goal));
        }
        if !report.errors.is_empty() {
            body = body
                .child(heading("Falhas de leitura"))
                .children(report.errors.iter().cloned());
        }
        body.child("Projeção por pixel no centro, com exposições independentes e a mesma mistura de durações. Deslocamentos, gradientes e Bayer podem afetar o resultado.")
    }
}

fn group_card(title: &str, g: &Group, goal: f64) -> Div {
    let width = if g.fwhm > 0. {
        format!("{:.2} px", g.fwhm)
    } else {
        "—".to_owned()
    };
    let counts = format!(
        "{} imagens  ·  {:.2} min  ·  {} usadas no SNR",
        g.frames,
        g.seconds / 60.,
        g.used
    );
    let quality = format!(
        "FWHM mediana   {width}  ·  Estrelas (mediana)   {:.0}  ·  Possíveis rastros   {}",
        g.star_count, g.trails
    );
    let mut card = col()
        .flex_shrink_0()
        .rounded_md()
        .bg(rgb(PANEL))
        .p_3()
        .child(
            div()
                .text_color(rgb(CYAN))
                .child(title.to_owned()),
        )
        .child(counts)
        .child(quality);
    match g.project(goal) {
        Ok(e) => {
            let result = if e.extra == 0 {
                "Meta atingida".to_owned()
            } else {
                format!(
                    "Faltam {} exposições em média ({:.2} min)",
                    e.extra,
                    e.extra_seconds / 60.
                )
            };
            card = card.child(heading(format!(
                "SNR estimado   {:.2}  ·  {result}",
                e.current
            )));
            if g.background_only {
                card = card.child(
                    "Sem EGAIN. A estimativa usa só o ruído de fundo e pode superestimar o SNR.",
                );
            }
        }
        Err(reason) => card = card.child(div().text_color(rgb(0xffb270)).child(reason)),
    }
    if g.unknown_type > 0 {
        card = card.child(format!(
            "{} sem tipo declarado, tratadas como imagens do alvo.",
            g.unknown_type
        ));
    }
    if g.used < g.frames {
        card = card.child(format!(
            "Fora da projeção   {} sem duração  ·  {} sem sinal ou ruído válido",
            g.missing_time,
            g.frames - g.used - g.missing_time
        ));
    }
    card
}
