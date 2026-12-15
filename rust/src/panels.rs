use super::*;
pub fn row() -> Div {
    div().flex().items_center().gap_1().flex_shrink_0()
}
pub fn col() -> Div {
    div().flex().flex_col().gap_2()
}
pub fn label(s: impl Into<String>) -> Div {
    div().min_w_0().flex_1().truncate().child(s.into())
}
pub fn btn(
    cx: &Context<Viewer>,
    id: &'static str,
    title: impl Into<String>,
    active: bool,
    action: impl Fn(&mut Viewer, &mut Context<Viewer>) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .whitespace_nowrap()
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .text_color(rgb(INK))
        .bg(rgb(if active { 0x245acc } else { 0x273449 }))
        .hover(|s| s.bg(rgb(0x39619b)))
        .child(title.into())
        .on_click(cx.listener(move |v, _, _, cx| {
            action(v, cx);
            cx.notify();
        }))
}
pub fn modal_button(
    cx: &Context<Viewer>,
    id: &'static str,
    title: &'static str,
    p: Modal,
) -> Stateful<Div> {
    btn(cx, id, title, false, move |v, _| {
        v.edit = None;
        v.s.play = false;
        v.modal = Some(p);
        v.modal_error.clear();
        v.drag = None;
        v.slider = None;
        if p == Modal::Batch {
            v.s.include = false;
            v.s.all = v.s.visible.is_empty() || v.s.visible.len() == v.s.items.len();
        }
        if p == Modal::Export {
            v.s.categories = [
                false,
                v.s.items.iter().any(|t| v.s.review.state(&t.path) == 1),
                false,
                false,
            ];
        }
    })
}
fn heading(s: impl Into<String>) -> Div {
    div()
        .text_color(rgb(CYAN))
        .font_weight(FontWeight::SEMIBOLD)
        .child(s.into())
}
impl Viewer {
    pub fn sheet(&self, columns: usize, cx: &Context<Self>) -> Div {
        let count = self.s.visible.len().div_ceil(columns);
        let list = uniform_list(
            "sheet",
            count,
            cx.processor(move |v, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|r| {
                    let mut line = row().w_full().h(px(160.)).gap_2();
                    for pos in r * columns..(r + 1) * columns {
                        let Some(&i) = v.s.visible.get(pos) else {
                            line = line.child(div().flex_1());
                            continue;
                        };
                        let item = &v.s.items[i];
                        let mut preview = div()
                            .w_full()
                            .h(px(108.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(0x080e17));
                        if let Some(img) = &item.thumb {
                            preview = preview.child(
                                gpui::img(img.clone())
                                    .image_cache(&v.thumbs)
                                    .size_full()
                                    .object_fit(ObjectFit::Contain),
                            );
                        } else {
                            preview = preview.child(if item.error.is_empty() {
                                "…"
                            } else {
                                "Erro de leitura"
                            });
                        }
                        line = line.child(
                            col()
                                .id(("preview", i))
                                .flex_1()
                                .min_w_0()
                                .p_2()
                                .rounded_md()
                                .bg(rgb(PANEL))
                                .hover(|s| s.bg(rgb(0x233c57)))
                                .cursor_pointer()
                                .child(preview)
                                .child(
                                    row()
                                        .child(
                                            div()
                                                .text_color(rgb(if item.q.trail() {
                                                    PINK
                                                } else {
                                                    COLORS[v.s.review.state(&item.path)]
                                                }))
                                                .child(if item.q.trail() {
                                                    "Rastro"
                                                } else {
                                                    "●"
                                                }),
                                        )
                                        .child(label(name(&item.path))),
                                )
                                .on_click(cx.listener(move |v, _, _, cx| v.select(i, cx))),
                        );
                    }
                    line
                })
                .collect()
            }),
        )
        .w_full()
        .flex_1()
        .min_h_0();
        col()
            .size_full()
            .p_3()
            .child(heading(self.status.clone()))
            .child(list)
    }
    pub fn progress(&self) -> Div {
        let total = self.s.items.len();
        let done = self.s.done;
        let fraction = done as f32 / total.max(1) as f32;
        row()
            .px_3()
            .py_1()
            .gap_3()
            .bg(rgb(0x101725))
            .child(format!("Gerando miniaturas   {done} / {total}"))
            .child(
                div()
                    .flex_1()
                    .h(px(5.))
                    .rounded_full()
                    .bg(rgb(0x32445e))
                    .child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(rgb(CYAN))
                            .w(relative(fraction)),
                    ),
            )
            .child(format!("{:.0}%", fraction * 100.))
    }
    pub fn gallery(&self, cx: &Context<Self>) -> Div {
        let s = &self.s;
        let state = ["Todas", "Neutras", "Aprovadas", "Rejeitadas", "Favoritas"][s.rating];
        let quality = [
            "Qualidade",
            "Acima do limite",
            "Dentro do limite",
            "Sem medição",
            "Possível rastro",
        ][s.quality];
        let list = uniform_list(
            "gallery",
            s.visible.len(),
            cx.processor(|v, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|pos| {
                        let i = v.s.visible[pos];
                        let t = &v.s.items[i];
                        let rating = v.s.review.state(&t.path);
                        let selected = v.path.is_some() && v.s.index == i;
                        let mut pic = div()
                            .w_full()
                            .h(px(90.))
                            .bg(rgb(0x080d16))
                            .rounded_md()
                            .flex()
                            .items_center()
                            .justify_center();
                        if let Some(img) = &t.thumb {
                            pic = pic.child(
                                gpui::img(img.clone())
                                    .image_cache(&v.thumbs)
                                    .size_full()
                                    .object_fit(ObjectFit::Contain),
                            );
                        } else {
                            pic = pic.child(if t.error.is_empty() {
                                "…"
                            } else {
                                "Erro de leitura"
                            });
                        }
                        let note = if t.q.trail() {
                            "Rastro"
                        } else if v.s.high(i) {
                            "Revisar"
                        } else {
                            ["—", "Aprovada", "Rejeitada", "Favorita"][rating]
                        };
                        col()
                            .id(("thumb", i))
                            .w_full()
                            .h(px(154.))
                            .gap_1()
                            .p_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(if selected { 0x233c57 } else { PANEL }))
                            .border_1()
                            .border_color(rgb(if selected { CYAN } else { PANEL }))
                            .child(pic)
                            .child(div().truncate().child(name(&t.path).to_owned()))
                            .child(
                                row()
                                    .child(
                                        label(if v.s.width(i) > 0. {
                                            format!("{} · {:.2}{}", i + 1, v.s.width(i), v.s.unit())
                                        } else {
                                            format!("{} · —", i + 1)
                                        })
                                        .text_color(rgb(MUTED)),
                                    )
                                    .child(
                                        div()
                                            .text_color(rgb(if t.q.trail() {
                                                PINK
                                            } else if v.s.high(i) {
                                                0xffa650
                                            } else {
                                                COLORS[rating]
                                            }))
                                            .child(note),
                                    ),
                            )
                            .on_click(cx.listener(move |v, _, _, cx| v.select(i, cx)))
                    })
                    .collect()
            }),
        )
        .track_scroll(s.scroll.clone())
        .flex_1()
        .min_h_0()
        .w_full();
        col()
            .w(px(202.))
            .flex_shrink_0()
            .p_2()
            .bg(rgb(PANEL))
            .child(heading(format!(
                "Sessão   {} / {}   ·   {} visíveis",
                s.done,
                s.items.len(),
                s.visible.len()
            )))
            .child(
                row()
                    .child(btn(
                        cx,
                        "state",
                        format!("{state} ›"),
                        s.rating != 0,
                        |v, cx| {
                            v.s.rating = (v.s.rating + 1) % 5;
                            v.refilter(cx);
                        },
                    ))
                    .child(btn(cx, "clear", "Limpar", false, |v, cx| {
                        v.s.quality = 0;
                        v.s.rating = 0;
                        v.refilter(cx);
                    })),
            )
            .child(btn(
                cx,
                "quality",
                format!("{quality}  ›"),
                s.quality != 0,
                |v, cx| {
                    v.s.quality = (v.s.quality + 1) % 5;
                    v.refilter(cx);
                },
            ))
            .child(list)
            .child(modal_button(cx, "batch", "Aprovar todas…", Modal::Batch))
    }
    pub fn actions(&self, cx: &Context<Self>) -> Div {
        let mut bar = row().p_1();
        if let Some(t) = self
            .s
            .items
            .get(self.s.index)
            .filter(|_| self.path.is_some())
        {
            let rating = self.s.review.state(&t.path);
            for (i, id, title) in [
                (1, "approve", "A  Aprovar"),
                (2, "reject", "R  Rejeitar"),
                (3, "fav", "F  Favorita"),
                (0, "neutral", "U  Neutra"),
            ] {
                bar = bar.child(btn(cx, id, title, rating == i, move |v, cx| {
                    v.rate(i, false, cx)
                }));
            }
        }
        bar.child(btn(
            cx,
            "play",
            if self.s.play { "Pausar" } else { "Reproduzir" },
            self.s.play,
            Self::play,
        ))
    }
    pub fn graph(&self, cx: &Context<Self>) -> Div {
        let s = &self.s;
        let max = s
            .visible
            .iter()
            .map(|&i| s.value(i))
            .fold(if s.metric == 0 { s.cutoff } else { 0. }, f64::max)
            .max(0.00001);
        let mut bars = div()
            .flex()
            .relative()
            .items_end()
            .w_full()
            .h(px(66.))
            .overflow_hidden();
        for &i in &s.visible {
            let t = &s.items[i];
            let rating = s.review.state(&t.path);
            let color = if self.path.is_some() && i == s.index {
                CYAN
            } else if s.high(i) {
                0xffa650
            } else {
                COLORS[rating]
            };
            let height = (s.value(i) / max * 62.).max(4.) as f32;
            bars = bars.child(
                div()
                    .id(("bar", i))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_end()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x31415c)))
                    .child(
                        div()
                            .w_full()
                            .h(px(height))
                            .mr(px(1.))
                            .bg(rgb(color))
                            .when(t.q.trail(), |b| b.child(div().h(px(4.)).bg(rgb(PINK)))),
                    )
                    .on_click(cx.listener(move |v, _, _, cx| v.select(i, cx))),
            );
        }
        if s.metric == 0 && s.cutoff > 0. {
            bars = bars.child(
                div()
                    .absolute()
                    .bottom(px((s.cutoff / max * 62.) as f32))
                    .w_full()
                    .h(px(1.))
                    .bg(rgb(0xffab57)),
            );
        }
        col()
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .p_2()
            .gap_1()
            .child(
                row()
                    .child(btn(
                        cx,
                        "metric",
                        format!("{} ›", METRICS[s.metric]),
                        false,
                        |v, _| {
                            v.s.metric = (v.s.metric + 1) % 6;
                            v.s.rebuild();
                        },
                    ))
                    .child(modal_button(cx, "limit", "Limite", Modal::Limit))
                    .child(modal_button(cx, "table", "Medições", Modal::Table))
                    .child(
                        label(if s.cutoff > 0. {
                            format!("  {:.2}{}  ·  rosa = rastro", s.cutoff, s.unit())
                        } else {
                            "  Rosa = rastro".into()
                        })
                        .text_color(rgb(PINK)),
                    ),
            )
            .child(bars)
    }
    pub fn inspector(&self, cx: &Context<Self>) -> Stateful<Div> {
        let mut side = col()
            .id("data")
            .w(px(242.))
            .flex_shrink_0()
            .p_3()
            .bg(rgb(PANEL))
            .overflow_y_scroll();
        let s = &self.s;
        if let Some(t) = s.items.get(s.index).filter(|_| self.path.is_some()) {
            let q = t.q;
            if q.trail() {
                side = side.child(
                    div()
                        .text_color(rgb(PINK))
                        .child(format!("Possível rastro  ·  {}/{}", q.aligned, q.sources)),
                );
            }
            if s.high(s.index) {
                side = side.child(
                    div()
                        .text_color(rgb(0xffa650))
                        .child("FWHM acima do limite"),
                );
            }
        }
        let Some(f) = &self.frame else { return side };
        let stats = if self.color {
            &f.color_stats
        } else {
            &f.raw_stats
        };
        let rgb_bins = f.rgb.as_ref().filter(|_| self.color);
        let peak = rgb_bins
            .map_or_else(
                || stats.bins.iter().max(),
                |bins| bins.iter().flatten().max(),
            )
            .copied()
            .unwrap_or(1)
            .max(1) as f32;
        let mut graph = div()
            .h(px(78.))
            .bg(rgb(0x080d16))
            .flex_shrink_0()
            .flex()
            .items_end();
        for i in 0..64 {
            let mut bar = div().relative().h_full().flex_1();
            let mut add = |count: usize, color: u32| {
                let h = 74. * (count as f32).ln_1p() / peak.ln_1p();
                bar = std::mem::replace(&mut bar, div()).child(
                    div()
                        .absolute()
                        .bottom_0()
                        .w_full()
                        .h(px(h))
                        .bg(rgba(color)),
                );
            };
            if let Some(bins) = rgb_bins {
                for c in 0..3 {
                    add(bins[c][i], [0xff6266ad, 0x45ea99ad, 0x639dffad][c]);
                }
            } else {
                add(stats.bins[i], 0x53d8c9ff);
            }
            graph = graph.child(bar);
        }
        let (lo, hi) = self.effective();
        side = side
            .child(heading("Histograma"))
            .child(graph)
            .child(format!("Preto  {lo:.1}       Branco  {hi:.1}"))
            .child(self.slider(cx, "dark", 0))
            .child(self.slider(cx, "light", 1))
            .child(
                row()
                    .child(modal_button(cx, "levels", "Níveis", Modal::Levels))
                    .child(modal_button(cx, "headers", "FITS", Modal::Header))
                    .child(modal_button(cx, "max", "Limite", Modal::Limit)),
            );
        for (id, title, val, brightness) in [
            ("bright", "Brilho", self.brightness, true),
            ("stretch", "Stretch", self.contrast, false),
        ] {
            side = side
                .child(
                    row()
                        .child(label(format!("{title}   {val:.2}")))
                        .child(btn(cx, id, "−", false, move |v, cx| {
                            v.adjust(brightness, 0.9, cx)
                        }))
                        .child(btn(
                            cx,
                            if brightness { "bplus" } else { "cplus" },
                            "+",
                            false,
                            move |v, cx| v.adjust(brightness, 1. / 0.9, cx),
                        )),
                )
                .child(self.slider(
                    cx,
                    if brightness { "brightness" } else { "contrast" },
                    if brightness { 2 } else { 3 },
                ));
        }
        side = side.child(heading("Qualidade"));
        if s.index < s.done {
            let q = s.items[s.index].q;
            for (i, key) in METRICS.iter().enumerate() {
                let value = if i == 0 {
                    format!(
                        "{:.2} px   {:.2}{}",
                        q.metrics[0],
                        s.width(s.index),
                        s.unit()
                    )
                } else if i == 3 {
                    format!("{}", q.metrics[i])
                } else {
                    format!("{:.2}", q.metrics[i])
                };
                side = side.child(row().child(label(*key).text_color(rgb(MUTED))).child(
                    if i < 3 && q.metrics[3] == 0. {
                        "—".into()
                    } else {
                        value
                    },
                ));
            }
            side = side.child(format!("Escala FITS   {:.4} ″/px", q.scale));
        } else {
            side = side.child("Analisando…");
        }
        side = side.child(heading(format!(
            "{} × {}    {}",
            f.width,
            f.height,
            f.pattern.as_deref().unwrap_or("Mono")
        )));
        for (k, val) in &f.info {
            side = side.child(
                row()
                    .child(div().w(px(82.)).text_color(rgb(MUTED)).child(k.clone()))
                    .child(label(val.clone())),
            );
        }
        side
    }
    fn slider(&self, cx: &Context<Self>, id: &'static str, index: usize) -> Stateful<Div> {
        let f = self.frame.as_ref().unwrap();
        let (low, high) = if self.color {
            f.color_stats.levels
        } else {
            f.raw_stats.levels
        };
        let span = (high - low).max(f64::EPSILON);
        let min = low - span * 0.15;
        let range = span * 1.65;
        let (a, b) = self.effective();
        let position = match index {
            0 => (a - min) / range,
            1 => (b - min) / range,
            2 => self.brightness.log2() / 6. + 0.5,
            _ => self.contrast.log2() / 6. + 0.5,
        }
        .clamp(0., 1.) as f32;
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let target = bounds.clone();
        let update = move |v: &mut Self, x: Pixels, cx: &mut Context<Self>| {
            let b = bounds.get();
            if b.size.width <= px(0.) {
                return;
            }
            let t = f64::from(((x - b.origin.x) / b.size.width).clamp(0., 1.));
            let value = min + t * range;
            let (lo, hi) = v.effective();
            match index {
                0 => v.levels = Some((value.min(hi - range / 1000.), hi)),
                1 => v.levels = Some((lo, value.max(lo + range / 1000.))),
                2 => v.brightness = 2f64.powf((t - 0.5) * 6.),
                _ => v.contrast = 2f64.powf((t - 0.5) * 6.),
            }
            v.process(cx);
        };
        let click = update.clone();
        div()
            .id(id)
            .relative()
            .w_full()
            .h(px(12.))
            .flex_shrink_0()
            .cursor_pointer()
            .child(canvas(|_, _, _| (), move |b, _, _, _| target.set(b)).size_full())
            .child(
                div()
                    .absolute()
                    .top(px(4.))
                    .h(px(4.))
                    .rounded_full()
                    .w_full()
                    .bg(rgb(0x32445e))
                    .child(
                        div()
                            .h_full()
                            .rounded_full()
                            .w(relative(position))
                            .bg(rgb(CYAN)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(position * 0.96))
                    .size(px(11.))
                    .rounded_full()
                    .bg(rgb(INK)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |v, e: &MouseDownEvent, _, cx| {
                    v.slider = Some(index);
                    click(v, e.position.x, cx);
                }),
            )
            .on_mouse_move(cx.listener(move |v, e: &MouseMoveEvent, _, cx| {
                if e.dragging() && v.slider == Some(index) {
                    update(v, e.position.x, cx);
                }
            }))
    }
    fn adjust(&mut self, brightness: bool, factor: f64, cx: &mut Context<Self>) {
        let v = if brightness {
            &mut self.brightness
        } else {
            &mut self.contrast
        };
        *v = (*v * factor).clamp(0.1, 8.);
        self.process(cx);
    }

    fn field(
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
    pub fn dialog(&self, modal: Modal, window: &Window, cx: &Context<Self>) -> Div {
        let viewport = window.viewport_size();
        let (title, width, height) = modal.layout(viewport.width.into(), viewport.height.into());
        let header = row()
            .px_4()
            .py_3()
            .bg(rgb(PANEL))
            .border_b_1()
            .border_color(rgb(0x304059))
            .child(label(title).text_base().font_weight(FontWeight::SEMIBOLD))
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
        let s = &self.s;
        let mut p = col()
            .id(("modal-body", modal as usize))
            .overflow_y_scroll()
            .p_4()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap_3();
        match modal {
            Modal::About => {
                p = p
                    .child(heading("AstroLens · Rust 0.1.0"))
                    .child("Visualização e análise de imagens FITS")
                    .child("Desenvolvido por Helder Guilherme Farias")
            }
            Modal::Header => {
                p = p.child(self.field(
                    cx,
                    "search",
                    Field::Search,
                    "Pesquisar",
                    self.search.clone(),
                ));
                if let Some(f) = &self.frame {
                    for card in &f.cards {
                        if card.to_uppercase().contains(&self.search.to_uppercase()) {
                            p = p.child(div().flex_shrink_0().child(card.clone()));
                        }
                    }
                }
            }
            Modal::Levels => {
                let (lo, hi) = self.effective();
                p = p
                    .child(heading("Clique no campo, digite e pressione Enter"))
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
                    );
            }
            Modal::Limit => {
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
                p = p
                    .child(heading(format!("FWHM · escala e limite   /   {active}")))
                    .child("Escala do cabeçalho = XPIXSZ / FOCALLEN × 206,265")
                    .child(
                        row()
                            .child(btn(cx, "head", "Cabeçalho", s.mode == 0, |v, cx| {
                                v.s.mode = 0;
                                v.s.maximum = 0.;
                                v.refilter(cx);
                            }))
                            .child(btn(cx, "px", "Pixels", s.mode == 2, |v, cx| {
                                v.s.mode = 2;
                                v.s.maximum = 0.;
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
                    .child(summary);
            }
            Modal::Batch => {
                p = p.child(heading("Escolha as exposições para aprovar"));
                if s.done < s.items.len() {
                    return p.child("Aguarde o fim da análise para verificar os rastros.");
                }
                if !s.visible.is_empty() {
                    p = p.child(
                        row()
                            .child(btn(
                                cx,
                                "visible",
                                format!("Filtro ({})", s.visible.len()),
                                !s.all,
                                |v, _| v.s.all = false,
                            ))
                            .child(btn(
                                cx,
                                "all",
                                format!("Sessão ({})", s.items.len()),
                                s.all,
                                |v, _| v.s.all = true,
                            )),
                    );
                }
                let n = s.targets(true).len();
                let title = if s.include {
                    "✓ Incluir possíveis rastros"
                } else {
                    "Incluir possíveis rastros"
                };
                p = p.child(btn(cx, "trails", title, s.include, |v, _| {
                    v.s.include = !v.s.include
                }));
                p = p.child(
                    "A confirmação substitui as classificações, inclusive rejeitadas e favoritas.",
                );
                if n > 0 {
                    p = p.child(btn(
                        cx,
                        "confirm",
                        format!("Confirmar aprovação de {n}"),
                        true,
                        |v, cx| v.rate(1, true, cx),
                    ));
                } else {
                    p = p.child("Nenhuma exposição elegível");
                }
            }
            Modal::Export => {
                p = p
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
                    p = p.child(btn(
                        cx,
                        id,
                        format!(
                            "{} {}  ·  {count}",
                            if s.categories[i] { "✓" } else { "○" },
                            LABELS[i]
                        ),
                        s.categories[i],
                        move |v, _| {
                            v.modal_error.clear();
                            v.s.categories[i] = !v.s.categories[i];
                        },
                    ));
                }
                let n = s.targets(false).len();
                p = p
                    .child("Confira os possíveis rastros já classificados antes de exportar.")
                    .child(btn(
                        cx,
                        "dest",
                        format!("Escolher destino · {n} arquivos"),
                        true,
                        |v, cx| v.choose(true, true, cx),
                    ));
            }
            Modal::Table => {
                p = p.child(row().child(heading("Ordenação")).child(btn(
                    cx,
                    "order",
                    if s.descending {
                        "Decrescente"
                    } else {
                        "Crescente"
                    },
                    false,
                    |v, _| {
                        v.s.descending = !v.s.descending;
                        v.s.rebuild();
                    },
                )));
                let mut keys = row().flex_wrap();
                for (i, &key) in METRICS.iter().enumerate() {
                    keys = keys.child(btn(cx, key, key, s.metric == i, move |v, _| {
                        v.s.metric = i;
                        v.s.rebuild();
                    }));
                }
                p = p.child(keys).child(format!(
                    "Arquivo      ·      Estrelas      ·      {} {}      ·      Avaliação",
                    METRICS[s.metric],
                    if s.metric == 0 { s.unit() } else { "" }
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
                    p = p.child(
                        row()
                            .id(("measurement", i))
                            .p_2()
                            .cursor_pointer()
                            .bg(rgb(PANEL))
                            .hover(|s| s.bg(rgb(0x223752)))
                            .child(label(format!("{}    {}", i + 1, name(&t.path))))
                            .child(div().w(px(66.)).child(format!("★ {}", t.q.metrics[3])))
                            .child(div().w(px(100.)).child(format!("{:.3}", s.value(i))))
                            .child(
                                div()
                                    .w(px(160.))
                                    .text_color(rgb(if t.q.trail() { PINK } else { MUTED }))
                                    .child(status.to_owned()),
                            )
                            .on_click(cx.listener(move |v, _, _, cx| {
                                v.s.rating = 0;
                                v.s.quality = 0;
                                v.s.rebuild();
                                v.close_modal();
                                v.select(i, cx);
                            })),
                    );
                }
            }
        }
        p
    }
}

// The session owns only PNG paths. Keep a bounded working set of decoded
// thumbnails shared by the virtualized filmstrip and grid.
pub struct Thumbnails {
    images: Entity<RetainAllImageCache>,
    recent: std::collections::VecDeque<Resource>,
}
impl Thumbnails {
    pub fn new(cx: &mut App) -> Entity<Self> {
        let images = RetainAllImageCache::new(cx);
        cx.new(|_| Self {
            images,
            recent: Default::default(),
        })
    }
}
impl ImageCache for Thumbnails {
    fn load(
        &mut self,
        key: &Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        self.recent.retain(|r| r != key);
        self.recent.push_back(key.clone());
        // Allow for both lists on large displays, without retaining the whole folder.
        let size = window.viewport_size();
        let capacity = 32.max(
            ((f32::from(size.width) / 190.).ceil() as usize + 2)
                * ((f32::from(size.height) / 150.).ceil() as usize + 2),
        );
        self.images.update(cx, |cache, cx| {
            while self.recent.len() > capacity {
                if let Some(old) = self.recent.pop_front() {
                    cache.remove(&old, window, cx);
                }
            }
            cache.load(key, window, cx)
        })
    }
}
