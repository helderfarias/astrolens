use super::*;

impl Viewer {
    fn viewport_events(&self, cx: &Context<Self>) -> Stateful<Div> {
        div()
            .id("view")
            .relative()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .on_hover(cx.listener(|v, hover: &bool, _, cx| {
                if !*hover {
                    v.pixel.clear();
                    v.drag = None;
                    cx.notify();
                }
            }))
            .on_scroll_wheel(cx.listener(|this, e: &ScrollWheelEvent, _, cx| {
                if this.texture.is_some() {
                    let dy = f32::from(e.delta.pixel_delta(px(18.)).y);
                    let old = this.zoom;
                    this.zoom = (this.zoom * (dy * 0.009).exp()).clamp(0.1, 32.);
                    let delta = e.position - this.viewport.get().center() - this.offset;
                    this.offset += delta * (1. - this.zoom / old);
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, _| this.drag = Some(e.position)),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                if this.frame.is_none() {
                    return;
                }

                this.pixel.clear();
                if let Some(f) = &this.frame {
                    let b = this.bounds.get();
                    let delta = e.position - b.origin;
                    if b.contains(&e.position) {
                        let x = (delta.x / b.size.width * f.width as f32) as usize;
                        let row = (delta.y / b.size.height * f.height as f32) as usize;
                        if x < f.width && row < f.height {
                            let y = f.height - 1 - row;
                            this.pixel = format!(
                                "X {}   Y {}    ·    {}",
                                x + 1,
                                y + 1,
                                f.samples[y * f.width + x]
                            );
                        }
                    }
                }

                cx.notify();
                if e.dragging() && this.slider.is_none() && this.drag.is_some() {
                    if let Some(prev) = this.drag.replace(e.position) {
                        this.offset = this.offset + e.position - prev;
                        cx.notify()
                    }
                } else {
                    this.drag = None
                }
            }))
    }

    fn image_view(&self, width: f32, cx: &Context<Self>) -> Stateful<Div> {
        let mut view = self.viewport_events(cx);

        if let (Some(texture), Some(f)) = (self.texture.clone(), &self.frame) {
            let (w, h, zoom, offset) = (f.width as f32, f.height as f32, self.zoom, self.offset);
            let entity = cx.weak_entity();
            let half = self.half;
            let busy = self.busy;
            let vp = self.viewport.clone();
            let bounds_cell = self.bounds.clone();
            view = view.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let factor = (f32::from(bounds.size.width) / w)
                            .min(f32::from(bounds.size.height) / h)
                            * zoom;
                        // Use one texel per 2x2 cell only when both axes are reduced at least 2x.
                        let desired = factor * window.scale_factor() <= 0.5;
                        if desired != half && !busy && w.max(h) > 2048. {
                            window.on_next_frame(move |_, cx| {
                                let _ = entity.update(cx, |v, cx| {
                                    if v.frame.is_some() && !v.busy && v.half != desired {
                                        v.half = desired;
                                        v.process(cx);
                                    }
                                });
                            });
                        }

                        let sz = size(px(w * factor), px(h * factor));
                        let origin =
                            bounds.center() - point(sz.width / 2., sz.height / 2.) + offset;
                        vp.set(bounds);
                        bounds_cell.set(Bounds::new(origin, sz));
                        if let Err(e) = window.paint_image(
                            Bounds::new(origin, sz),
                            Default::default(),
                            texture,
                            0,
                            false,
                        ) {
                            eprintln!("Falha de renderização: {e}")
                        } else if cfg!(debug_assertions)
                            && std::env::var_os("ASTROLENS_SMOKE").is_some()
                        {
                            // NoopTextSystem gives every glyph the same bounds and paints no text.
                            let fonts = window.text_system();
                            let face = fonts.resolve_font(&font(".SystemUIFont"));
                            let width = |ch| {
                                fonts
                                    .typographic_bounds(face, px(16.), ch)
                                    .unwrap()
                                    .size
                                    .width
                            };
                            assert!(width('W') > width('i'), "Métricas de fonte inválidas");
                            eprintln!("GPUI {w}x{h} -> {sz:?}");
                            window.on_next_frame(|_, cx| cx.quit());
                            cx.activate(true);
                        }
                    },
                )
                .size_full(),
            );
        } else {
            if self.path.is_none() && !self.session.visible.is_empty() {
                let available = width
                    - if self.gallery {
                        202.
                    } else {
                        0.
                    };
                view = view.child(self.sheet(((available - 24.) / 196.).max(1.) as usize, cx));
            } else {
                view = view.child(self.status.clone())
            }
        }

        view
    }

    fn toolbar(&self, width: f32, loaded: bool, cx: &Context<Self>) -> Div {
        let filename = self
            .path
            .as_deref()
            .map(|path| self.session.relative(path))
            .unwrap_or(if loaded {
                "Miniaturas"
            } else {
                "Visualizador FITS"
            });
        let mut top = row()
            .flex_wrap()
            .bg(rgb(PANEL))
            .p_2()
            .gap_2()
            .when(width >= 880., |b| {
                b.child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .child("AstroLens"),
                )
            })
            .child(btn(cx, "open", "Abrir FITS", true, |v, cx| {
                v.choose(false, false, cx)
            }))
            .child(btn(cx, "folder", "Pasta", false, |v, cx| {
                v.choose(true, false, cx)
            }))
            .child(label(filename).text_color(rgb(MUTED)));
        if loaded {
            top = top
                .child(btn(cx, "session", "Sessão", self.gallery, move |v, _| {
                    v.gallery = !v.gallery;
                    if width < 830. && v.gallery {
                        v.inspector = false;
                    }
                }))
                .child(modal_button(cx, "analyze", "Analisar", Modal::Analysis))
                .child(btn(cx, "graph", "Gráfico", self.chart, |v, _| {
                    v.chart = !v.chart
                }))
                .when(self.path.is_some(), |b| {
                    b.child(btn(
                        cx,
                        "data-toggle",
                        "Dados",
                        self.inspector && (width >= 830. || !self.gallery),
                        move |v, _| {
                            v.inspector = !v.inspector || (width < 830. && v.gallery);
                            if width < 830. && v.inspector {
                                v.gallery = false;
                            }
                        },
                    ))
                });
            top = if self.exporting.is_some() {
                top.child(btn(cx, "cancel", "Cancelar", true, |v, _| v.cancel()))
            } else {
                top.child(modal_button(cx, "export", "Exportar", Modal::Export))
            };
        }

        top.child(modal_button(cx, "about", "Sobre", Modal::About))
    }

    fn display_controls(&self, scale: f32, cx: &Context<Self>) -> Div {
        row()
            .gap_1()
            .when(
                self.frame
                    .as_ref()
                    .is_some_and(|f| f.pattern.is_some()),
                |b| {
                    b.child(btn(
                        cx,
                        "color",
                        if self.color {
                            "Cor"
                        } else {
                            "RAW"
                        },
                        self.color,
                        |v, cx| {
                            v.color = !v.color;
                            v.process(cx);
                        },
                    ))
                },
            )
            .child(btn(
                cx,
                "auto",
                "Auto",
                self.auto && self.levels.is_none(),
                |v, cx| {
                    v.auto = true;
                    v.levels = None;
                    v.locked = false;
                    v.brightness = 1.;
                    v.contrast = 1.;
                    v.process(cx);
                },
            ))
            .child(btn(cx, "linear", "Linear", !self.auto, |v, cx| {
                v.auto = false;
                v.levels = None;
                v.locked = false;
                v.brightness = 1.;
                v.contrast = 1.;
                v.process(cx);
            }))
            .child(btn(cx, "fit", "Ajustar", false, |v, _| v.reset()))
            .child(btn(cx, "one", "1:1", false, move |v, _| {
                if let Some(f) = &v.frame {
                    let b = v.viewport.get();
                    let fit = (f32::from(b.size.width) / f.width as f32)
                        .min(f32::from(b.size.height) / f.height as f32);
                    if fit > 0. {
                        v.zoom = 1. / (fit * scale);
                        v.offset = Point::default();
                    }
                }
            }))
    }

    fn status_bar(&self, loaded: bool) -> Div {
        row()
            .bg(rgb(0x101725))
            .px_3()
            .py_1()
            .text_color(rgb(MUTED))
            .when(self.path.is_some(), |b| {
                b.child(format!("Zoom {:.2}×   ·   {}", self.zoom, self.pixel))
            })
            .child(label(if self.message.is_empty() {
                if self.path.is_some() {
                    "Role para ampliar   ·   Arraste para mover   ·   Esc para miniaturas".into()
                } else if loaded {
                    format!(
                        "{} de {} arquivos visíveis",
                        self.session.visible.len(),
                        self.session.items.len()
                    )
                } else {
                    "Abra uma pasta para gerar miniaturas".into()
                }
            } else {
                self.message.clone()
            }))
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let loaded = !self.session.items.is_empty();

        let view = self.image_view(width, cx);
        let top = self.toolbar(width, loaded, cx);
        let controls = self.display_controls(window.scale_factor(), cx);

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x070b12))
            .text_color(rgb(INK))
            .text_xs()
            .track_focus(&self.focus)
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, _, _| {
                    v.slider = None;
                    v.drag = None;
                }),
            )
            .on_key_down(cx.listener(|v, e, _, cx| v.key(e, cx)))
            .on_drop(cx.listener(|v, paths: &ExternalPaths, _, cx| {
                if v.modal.is_none()
                    && let Some(p) = paths.paths().first()
                {
                    v.open(p.clone(), cx);
                }
            }));
        if self.session.done < self.session.items.len() {
            root = root.child(self.progress());
        }

        root = root.child(top);
        if loaded {
            root = root.child(
                row()
                    .p_1()
                    .flex_wrap()
                    .justify_between()
                    .when(self.path.is_some(), |b| {
                        b.child(
                            row()
                                .child(btn(cx, "grid", "‹ Miniaturas", false, Self::show_sheet))
                                .child(controls),
                        )
                    })
                    .child(self.actions(cx)),
            );
        }

        let mut center = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(view);
        if loaded && self.chart {
            center = center.child(self.graph(cx));
        }

        root = root.child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .when(loaded && self.gallery, |b| b.child(self.gallery(cx)))
                .child(center)
                .when(
                    self.path.is_some() && self.inspector && (width >= 830. || !self.gallery),
                    |b| b.child(self.inspector(cx)),
                ),
        );

        root = root.child(self.status_bar(loaded));

        if let Some(modal) = self.modal {
            root = root.child(self.dialog(modal, window, cx));
            if let Some(report) = &self.analysis.report
                && std::env::var_os("ASTROLENS_ANALYSIS_SMOKE").is_some()
            {
                assert_eq!(report.done, self.session.items.len());
                eprintln!(
                    "Análise concluída · {} arquivos · {} grupos · {} falhas",
                    report.done,
                    report.groups.len(),
                    report.errors.len()
                );
                window.on_next_frame(|_, cx| cx.quit());
            }
        }
        root
    }
}
