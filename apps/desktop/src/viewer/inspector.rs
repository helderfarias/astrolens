use super::*;

impl Viewer {
    pub fn inspector(&self, cx: &Context<Self>) -> Stateful<Div> {
        let mut side = col()
            .id("data")
            .w(px(242.))
            .flex_shrink_0()
            .p_3()
            .bg(rgb(PANEL))
            .overflow_y_scroll();
        let s = &self.session;
        if let Some(t) = s
            .items
            .get(s.index)
            .filter(|_| self.path.is_some())
        {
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

        let Some(f) = &self.frame else {
            return side;
        };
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
                            if brightness {
                                "bplus"
                            } else {
                                "cplus"
                            },
                            "+",
                            false,
                            move |v, cx| v.adjust(brightness, 1. / 0.9, cx),
                        )),
                )
                .child(self.slider(
                    cx,
                    if brightness {
                        "brightness"
                    } else {
                        "contrast"
                    },
                    if brightness { 2 } else { 3 },
                ));
        }

        side = side
            .child(heading("Qualidade"))
            .child(modal_button(
                cx,
                "planner",
                "Planejar integração · SNR",
                Modal::Planner,
            ));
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
                side = side.child(
                    row()
                        .child(label(*key).text_color(rgb(MUTED)))
                        .child(if i < 3 && q.metrics[3] == 0. {
                            "—".into()
                        } else {
                            value
                        }),
                );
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
                    .child(
                        div()
                            .w(px(82.))
                            .text_color(rgb(MUTED))
                            .child(k.clone()),
                    )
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
}
