use super::*;

static NOTICES: std::sync::LazyLock<Vec<&str>> = std::sync::LazyLock::new(|| {
    include_str!("../../../../THIRD_PARTY_NOTICES.md")
        .split("\n### ")
        .collect()
});

#[derive(PartialEq, Clone, Copy)]
pub(super) enum Modal {
    Analysis,
    Planner,
    Table,
    Limit,
    Batch,
    Export,
    About,
    Notices,
    Header,
    Levels,
}

impl Modal {
    fn layout(self, w: f32, h: f32) -> (&'static str, f32, f32) {
        let (title, width, height): (&str, f32, f32) = match self {
            Self::Analysis => ("Análise da sessão", 790., 640.),
            Self::Planner => ("Planejar integração · SNR por pixel", 650., 620.),
            Self::Export => ("Exportar originais", 480., 382.),
            Self::About => ("Sobre o AstroLens", 440., 290.),
            Self::Notices => ("Licenças de terceiros", 840., 650.),
            Self::Levels => ("Níveis", 440., 258.),
            Self::Header => ("Cabeçalho FITS", 780., 640.),
            Self::Limit => ("Limite de FWHM", 492., 414.),
            Self::Table => ("Medições da sessão", 960., 640.),
            Self::Batch => ("Aprovar todas", 480., 300.),
        };
        (title, width.min(w - 32.), height.min(h - 32.))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    Goal,
    Plan(planner::Parameter),
    Scale,
    Max,
    Black,
    White,
    Search,
}

impl Viewer {
    pub(super) fn field(
        &self,
        cx: &Context<Self>,
        id: &'static str,
        key: Field,
        title: &str,
        value: String,
    ) -> Stateful<Div> {
        let active = self.edit == Some(key);
        let text = if active {
            format!("{}▏", self.input)
        } else {
            value
        };
        btn(cx, id, format!("{title}   {text}"), active, move |v, _| {
            v.modal_error.clear();
            v.edit = Some(key);
            v.input.clear();
            if key == Field::Search {
                v.search.clear();
            }
        })
    }

    pub(super) fn dialog(&self, modal: Modal, window: &Window, cx: &Context<Self>) -> Div {
        let viewport = window.viewport_size();
        let (title, width, height) = modal.layout(viewport.width.into(), viewport.height.into());
        let header = row()
            .px_4()
            .py_3()
            .bg(rgb(PANEL))
            .border_b_1()
            .border_color(rgb(0x304059))
            .child(
                label(title)
                    .text_base()
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .when(modal == Modal::Notices, |header| {
                header
                    .child(btn(cx, "previous-license", "‹", false, |v, _| {
                        v.notice_page = v.notice_page.saturating_sub(1);
                    }))
                    .child(format!("{} / {}", self.notice_page + 1, NOTICES.len()))
                    .child(btn(cx, "next-license", "›", false, |v, _| {
                        v.notice_page = (v.notice_page + 1).min(NOTICES.len() - 1);
                    }))
            })
            .child(btn(cx, "dismiss", "Fechar  ×", false, |v, _| {
                v.close_modal()
            }));
        let card = div()
            .flex()
            .flex_col()
            .w(px(width))
            .h(px(height))
            .rounded_lg()
            .overflow_hidden()
            .shadow_lg()
            .bg(rgb(0x0e1624))
            .border_1()
            .border_color(rgb(0x364963))
            .child(header)
            .child(self.detail(modal, cx))
            .when(!self.modal_error.is_empty(), |b| {
                b.child(
                    div()
                        .flex_shrink_0()
                        .px_4()
                        .py_2()
                        .bg(rgb(0x39202e))
                        .text_color(rgb(0xffb2c6))
                        .child(self.modal_error.clone()),
                )
            });
        // Keep the viewer mounted and isolate the whole sheet, including wheel events.
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x030711b8))
            .occlude()
            .child(card)
    }

    fn detail(&self, modal: Modal, cx: &Context<Self>) -> Stateful<Div> {
        let body = col()
            .id(match modal {
                Modal::Notices => ("notices", self.notice_page),
                _ => ("modal-body", modal as usize),
            })
            .overflow_y_scroll()
            .p_4()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap_3();

        match modal {
            Modal::Analysis => self.analysis_content(body, cx),
            Modal::Planner => self.planner(body, cx),
            Modal::About => self.about_content(body, cx),
            Modal::Notices => body.child(
                div()
                    .flex_shrink_0()
                    .w_full()
                    .child(NOTICES[self.notice_page]),
            ),
            Modal::Header => self.header_content(body, cx),
            Modal::Levels => self.levels_content(body, cx),
            Modal::Limit => self.limit_content(body, cx),
            Modal::Batch => self.batch_content(body, cx),
            Modal::Export => self.export_content(body, cx),
            Modal::Table => self.table_content(body, cx),
        }
    }

    fn about_content(&self, body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        body.child(heading(concat!("Versão ", env!("CARGO_PKG_VERSION"))))
            .child(env!("CARGO_PKG_DESCRIPTION"))
            .child(concat!("Desenvolvido por ", env!("CARGO_PKG_AUTHORS")))
            .child(concat!("Licença do AstroLens: ", env!("CARGO_PKG_LICENSE")))
            .child(btn(
                cx,
                "licenses",
                "Licenças de terceiros",
                false,
                |v, _| {
                    v.notice_page = 0;
                    v.modal = Some(Modal::Notices);
                },
            ))
    }

    fn header_content(&self, mut body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        body = body.child(self.field(
            cx,
            "search",
            Field::Search,
            "Pesquisar",
            self.search.clone(),
        ));
        if let Some(f) = &self.frame {
            for card in &f.cards {
                if card
                    .to_uppercase()
                    .contains(&self.search.to_uppercase())
                {
                    body = body.child(div().flex_shrink_0().child(card.clone()));
                }
            }
        }

        body
    }

    fn levels_content(&self, body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let (lo, hi) = self.effective();
        body.child(heading("Clique no campo, digite e pressione Enter"))
            .child(self.field(cx, "black", Field::Black, "Preto", lo.to_string()))
            .child(self.field(cx, "white", Field::White, "Branco", hi.to_string()))
            .child(
                row()
                    .child(btn(cx, "apply", "Aplicar", true, Self::apply))
                    .child(btn(cx, "lock", "Fixar níveis", self.locked, |v, cx| {
                        v.locked = !v.locked;
                        v.levels = v.locked.then(|| v.effective());
                        if !v.locked {
                            v.auto = true;
                        }

                        v.process(cx);
                    })),
            )
    }

    fn limit_content(&self, body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let s = &self.session;

        let active = ["Cabeçalho", "Escala fixa", "Pixels"][s.mode];
        let max = if s.maximum > 0. {
            s.maximum.to_string()
        } else {
            "Automático".into()
        };
        let summary = if s.cutoff > 0. {
            format!("Limite atual   {:.3} {}", s.cutoff, s.unit())
        } else {
            "São necessárias cinco medidas válidas ou um máximo manual.".into()
        };
        body.child(heading(format!("FWHM · escala e limite   /   {active}")))
            .child("Escala do cabeçalho = XPIXSZ / FOCALLEN × 206,265")
            .child(
                row()
                    .child(btn(cx, "head", "Cabeçalho", s.mode == 0, |v, cx| {
                        v.session.mode = 0;
                        v.session.maximum = 0.;
                        v.refilter(cx);
                    }))
                    .child(btn(cx, "px", "Pixels", s.mode == 2, |v, cx| {
                        v.session.mode = 2;
                        v.session.maximum = 0.;
                        v.refilter(cx);
                    })),
            )
            .child(self.field(
                cx,
                "fixed",
                Field::Scale,
                "Escala fixa ″/px",
                s.scale.to_string(),
            ))
            .child(self.field(cx, "maximum", Field::Max, "Máximo", max))
            .child("Digite e pressione Enter. Máximo vazio restaura o automático.")
            .child(btn(cx, "apply", "Aplicar", true, Self::apply))
            .child(format!(
                "Mediana   {:.3} {}    ·    Automático   {:.3} {}",
                s.center,
                s.unit(),
                s.automatic,
                s.unit()
            ))
            .child(summary)
    }

    fn batch_content(&self, mut body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let s = &self.session;

        body = body.child(heading("Escolha as exposições para aprovar"));
        if s.done < s.items.len() {
            return body.child("Aguarde o fim da análise para verificar os rastros.");
        }

        if !s.visible.is_empty() {
            body = body.child(
                row()
                    .child(btn(
                        cx,
                        "visible",
                        format!("Filtro ({})", s.visible.len()),
                        !s.all,
                        |v, _| v.session.all = false,
                    ))
                    .child(btn(
                        cx,
                        "all",
                        format!("Sessão ({})", s.items.len()),
                        s.all,
                        |v, _| v.session.all = true,
                    )),
            );
        }

        let n = s.targets(true).len();
        let title = if s.include {
            "✓ Incluir possíveis rastros"
        } else {
            "Incluir possíveis rastros"
        };
        body = body.child(btn(cx, "trails", title, s.include, |v, _| {
            v.session.include = !v.session.include
        }));
        body = body
            .child("A confirmação substitui as classificações, inclusive rejeitadas e favoritas.");
        if n > 0 {
            body = body.child(btn(
                cx,
                "confirm",
                format!("Confirmar aprovação de {n}"),
                true,
                |v, cx| v.rate(1, true, cx),
            ));
        } else {
            body = body.child("Nenhuma exposição elegível");
        }

        body
    }

    fn export_content(&self, mut body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let s = &self.session;

        body = body
            .child(heading("Categorias da sessão completa"))
            .child("Arquivos existentes serão preservados.");
        for (i, id) in ["neutral", "approved", "rejected", "favorite"]
            .into_iter()
            .enumerate()
        {
            let count = s
                .items
                .iter()
                .filter(|t| s.review.state(&t.path) == i)
                .count();
            body = body.child(btn(
                cx,
                id,
                format!(
                    "{} {}  ·  {count}",
                    if s.categories[i] {
                        "✓"
                    } else {
                        "○"
                    },
                    LABELS[i]
                ),
                s.categories[i],
                move |v, _| {
                    v.modal_error.clear();
                    v.session.categories[i] = !v.session.categories[i];
                },
            ));
        }

        let n = s.targets(false).len();
        body = body
            .child("Confira os possíveis rastros já classificados antes de exportar.")
            .child(btn(
                cx,
                "dest",
                format!("Escolher destino · {n} arquivos"),
                true,
                |v, cx| v.choose(true, true, cx),
            ));

        body
    }

    fn table_content(&self, mut body: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let s = &self.session;

        body = body.child(row().child(heading("Ordenação")).child(btn(
            cx,
            "order",
            if s.descending {
                "Decrescente"
            } else {
                "Crescente"
            },
            false,
            |v, _| {
                v.session.descending = !v.session.descending;
                v.session.rebuild();
            },
        )));
        let mut keys = row().flex_wrap();

        for (i, &key) in METRICS.iter().enumerate() {
            keys = keys.child(btn(cx, key, key, s.metric == i, move |v, _| {
                v.session.metric = i;
                v.session.rebuild();
            }));
        }

        body = body.child(keys).child(format!(
            "Arquivo      ·      Estrelas      ·      {} {}      ·      Avaliação",
            METRICS[s.metric],
            if s.metric == 0 {
                s.unit()
            } else {
                ""
            }
        ));

        for &i in &s.sorted {
            let t = &s.items[i];
            let status = if i >= s.done {
                "Pendente"
            } else if !t.error.is_empty() {
                &t.error
            } else if t.q.trail() {
                "Possível rastro"
            } else if t.q.metrics[3] == 0. {
                "Sem estrelas"
            } else if s.width(i) == 0. {
                "Sem escala"
            } else if s.high(i) {
                "Acima do limite"
            } else if s.cutoff > 0. {
                "Dentro do limite"
            } else {
                "Sem limite"
            };
            body = body.child(
                row()
                    .id(("measurement", i))
                    .p_2()
                    .cursor_pointer()
                    .bg(rgb(PANEL))
                    .hover(|s| s.bg(rgb(0x223752)))
                    .child(label(format!("{}    {}", i + 1, s.relative(&t.path))))
                    .child(
                        div()
                            .w(px(66.))
                            .child(format!("★ {}", t.q.metrics[3])),
                    )
                    .child(
                        div()
                            .w(px(100.))
                            .child(format!("{:.3}", s.value(i))),
                    )
                    .child(
                        div()
                            .w(px(160.))
                            .text_color(rgb(if t.q.trail() {
                                PINK
                            } else {
                                MUTED
                            }))
                            .child(status.to_owned()),
                    )
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.session.rating = 0;
                        v.session.quality = 0;
                        v.session.rebuild();
                        v.close_modal();
                        v.select(i, cx);
                    })),
            );
        }

        body
    }
}

#[cfg(test)]
mod modal_tests {
    use super::Modal;

    #[test]
    fn notices_include_source_downloads_and_license_texts() {
        let pages = &super::NOTICES;
        assert!(pages[0].contains("https://static.crates.io/crates/option-ext/"));
        assert!(pages[0].contains("https://static.crates.io/crates/dwrote/"));
        assert!(
            pages
                .iter()
                .any(|page| page.contains("Apache License"))
        );
        assert!(
            pages
                .iter()
                .any(|page| page.contains("Mozilla Public License"))
        );
    }

    #[test]
    fn dialogs_fit_small_windows_and_have_titles() {
        for modal in [
            Modal::Analysis,
            Modal::Planner,
            Modal::Export,
            Modal::About,
            Modal::Notices,
            Modal::Levels,
            Modal::Header,
            Modal::Limit,
            Modal::Table,
            Modal::Batch,
        ] {
            let (title, width, height) = modal.layout(560., 380.);
            assert!(!title.is_empty());
            assert!(width <= 528. && height <= 348.);
            assert!(width >= 320. && height >= 150.);
        }
    }
}
