use super::*;

impl Viewer {
    pub fn sheet(&self, columns: usize, cx: &Context<Self>) -> Div {
        let count = self.session.visible.len().div_ceil(columns);
        let list = uniform_list(
            "sheet",
            count,
            cx.processor(move |v, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|r| {
                    let mut line = row().w_full().h(px(160.)).gap_2();

                    for pos in r * columns..(r + 1) * columns {
                        let Some(&i) = v.session.visible.get(pos) else {
                            line = line.child(div().flex_1());
                            continue;
                        };
                        let item = &v.session.items[i];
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
                                                    COLORS[v.session.review.state(&item.path)]
                                                }))
                                                .child(if item.q.trail() {
                                                    "Rastro"
                                                } else {
                                                    "●"
                                                }),
                                        )
                                        .child(label(v.session.relative(&item.path))),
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
        let total = self.session.items.len();
        let done = self.session.done;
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
        let s = &self.session;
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
                        let i = v.session.visible[pos];
                        let t = &v.session.items[i];
                        let rating = v.session.review.state(&t.path);
                        let selected = v.path.is_some() && v.session.index == i;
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
                        } else if v.session.high(i) {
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
                            .bg(rgb(if selected {
                                0x233c57
                            } else {
                                PANEL
                            }))
                            .border_1()
                            .border_color(rgb(if selected {
                                CYAN
                            } else {
                                PANEL
                            }))
                            .child(pic)
                            .child(
                                div()
                                    .truncate()
                                    .child(v.session.relative(&t.path).to_owned()),
                            )
                            .child(
                                row()
                                    .child(
                                        label(if v.session.width(i) > 0. {
                                            format!(
                                                "{} · {:.2}{}",
                                                i + 1,
                                                v.session.width(i),
                                                v.session.unit()
                                            )
                                        } else {
                                            format!("{} · —", i + 1)
                                        })
                                        .text_color(rgb(MUTED)),
                                    )
                                    .child(
                                        div()
                                            .text_color(rgb(if t.q.trail() {
                                                PINK
                                            } else if v.session.high(i) {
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
                            v.session.rating = (v.session.rating + 1) % 5;
                            v.refilter(cx);
                        },
                    ))
                    .child(btn(cx, "clear", "Limpar", false, |v, cx| {
                        v.session.quality = 0;
                        v.session.rating = 0;
                        v.refilter(cx);
                    })),
            )
            .child(btn(
                cx,
                "quality",
                format!("{quality}  ›"),
                s.quality != 0,
                |v, cx| {
                    v.session.quality = (v.session.quality + 1) % 5;
                    v.refilter(cx);
                },
            ))
            .child(list)
            .child(modal_button(cx, "batch", "Aprovar todas…", Modal::Batch))
    }

    pub fn actions(&self, cx: &Context<Self>) -> Div {
        let mut bar = row().p_1();
        if let Some(t) = self
            .session
            .items
            .get(self.session.index)
            .filter(|_| self.path.is_some())
        {
            let rating = self.session.review.state(&t.path);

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
            if self.session.play {
                "Pausar"
            } else {
                "Reproduzir"
            },
            self.session.play,
            Self::play,
        ))
    }

    pub fn graph(&self, cx: &Context<Self>) -> Div {
        let s = &self.session;
        let max = s
            .visible
            .iter()
            .map(|&i| s.value(i))
            .fold(
                if s.metric == 0 {
                    s.cutoff
                } else {
                    0.
                },
                f64::max,
            )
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
                            v.session.metric = (v.session.metric + 1) % 6;
                            v.session.rebuild();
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
