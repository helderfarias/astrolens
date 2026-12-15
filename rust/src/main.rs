mod flow;
mod panels;
use astrolens::{
    Exposure,
    quality::{Quality, limits},
    session::{LABELS, Reviews, name},
};
use flow::Session;
use gpui::{prelude::*, *};
use std::{
    cell::Cell,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, atomic::AtomicBool},
};
const INK: u32 = 0xd9e5f7;
const MUTED: u32 = 0x96a9c4;
const PANEL: u32 = 0x151d2b;
const CYAN: u32 = 0x53d8c9;
const PINK: u32 = 0xff669b;
const COLORS: [u32; 4] = [0x70829d, 0x54c989, 0xe26868, 0xf3c459];
const METRICS: [&str; 6] = [
    "FWHM",
    "Excentricidade",
    "SNR",
    "Estrelas",
    "Fundo",
    "Ruído",
];
#[derive(PartialEq, Clone, Copy)]
enum Modal {
    Table,
    Limit,
    Batch,
    Export,
    About,
    Header,
    Levels,
}
impl Modal {
    fn layout(self, w: f32, h: f32) -> (&'static str, f32, f32) {
        let (title, width, height): (&str, f32, f32) = match self {
            Self::Export => ("Exportar originais", 480., 382.),
            Self::About => ("Sobre o AstroLens", 406., 214.),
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
enum Field {
    Scale,
    Max,
    Black,
    White,
    Search,
}
struct Viewer {
    focus: FocusHandle,
    thumbs: Entity<Thumbnails>,
    s: Session,
    modal: Option<Modal>,
    modal_error: String,
    edit: Option<Field>,
    input: String,
    search: String,
    generation: u64,
    clock: u64,
    exporting: Option<Arc<AtomicBool>>,
    frame: Option<Arc<Exposure>>,
    texture: Option<Arc<RenderImage>>,
    path: Option<PathBuf>,
    status: String,
    message: String,
    pixel: String,
    color: bool,
    auto: bool,
    locked: bool,
    levels: Option<(f64, f64)>,
    brightness: f64,
    contrast: f64,
    zoom: f32,
    offset: Point<Pixels>,
    drag: Option<Point<Pixels>>,
    dims: (usize, usize),
    viewport: Rc<Cell<Bounds<Pixels>>>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    slider: Option<usize>,
    half: bool,
    busy: bool,
    pending: bool,
    inspector: bool,
    gallery: bool,
    chart: bool,
}
// During click/key dispatch GPUI temporarily removes the active window
// from App.windows. Wait for it to return before removing the atlas entry.
fn release_image(image: Arc<RenderImage>, cx: &mut Context<Viewer>) {
    cx.defer(move |app| app.drop_image(image, None));
}
impl Viewer {
    fn new(focus: FocusHandle, cx: &mut App) -> Self {
        Self {
            focus,
            thumbs: Thumbnails::new(cx),
            s: Session::default(),
            modal: None,
            modal_error: String::new(),
            edit: None,
            input: String::new(),
            search: String::new(),
            generation: 0,
            clock: 0,
            exporting: None,
            frame: None,
            texture: None,
            path: None,
            status: "Abra ou arraste um arquivo FITS ou uma pasta".into(),
            message: String::new(),
            pixel: String::new(),
            color: true,
            auto: true,
            locked: false,
            levels: None,
            brightness: 1.,
            contrast: 1.,
            zoom: 1.,
            offset: Point::default(),
            drag: None,
            dims: (0, 0),
            viewport: Default::default(),
            bounds: Default::default(),
            slider: None,
            half: true,
            busy: false,
            pending: false,
            inspector: true,
            gallery: true,
            chart: true,
        }
    }
    fn reset(&mut self) {
        self.zoom = 1.;
        self.offset = Point::default();
        self.drag = None;
    }
    fn effective(&self) -> (f64, f64) {
        self.levels.unwrap_or_else(|| {
            self.frame.as_ref().map_or((0., 1.), |f| {
                if !self.auto {
                    f.range
                } else if self.color {
                    f.color_stats.levels
                } else {
                    f.raw_stats.levels
                }
            })
        })
    }
    fn process(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.status = "Preparando imagem…".into();
        cx.notify();
        if self.busy {
            self.pending = true;
            return;
        }
        self.busy = true;
        let cached = self.frame.clone();
        let half = self.half;
        let (color, auto, levels, b, c) = (
            self.color,
            self.auto,
            self.levels,
            self.brightness,
            self.contrast,
        );
        let job = cx.background_executor().spawn(async move {
            let f = match cached {
                Some(f) => f,
                None => Arc::new(Exposure::open(&path)?),
            };
            let img = f.display(color, auto, levels, b, c, half);
            anyhow::Ok((f, Arc::new(RenderImage::new([image::Frame::new(img)]))))
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |v, cx| {
                v.busy = false;
                if std::mem::take(&mut v.pending) {
                    v.process(cx);
                    return;
                }
                if let Some(old) = v.texture.take() {
                    release_image(old, cx);
                }
                match result {
                    Ok((f, img)) => {
                        if v.dims != (f.width, f.height) {
                            v.reset();
                            v.dims = (f.width, f.height);
                        }
                        v.status.clear();
                        v.frame = Some(f);
                        v.texture = Some(img);
                    }
                    Err(e) => v.status = format!("Falha ao abrir · {e}"),
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn close_modal(&mut self) {
        self.modal = None;
        self.modal_error.clear();
        self.edit = None;
        self.input.clear();
    }
    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if k.modifiers.platform || k.modifiers.control || k.modifiers.alt {
            return;
        }
        if k.key == "escape" && self.modal.is_some() {
            self.close_modal();
            cx.notify();
            return;
        }
        if let Some(field) = self.edit {
            match k.key.as_str() {
                "enter" => self.apply(cx),
                "backspace" => {
                    self.input.pop();
                }
                "delete" => self.input.clear(),
                _ => {
                    if let Some(s) = &k.key_char {
                        self.input.push_str(s);
                    }
                }
            }
            if field == Field::Search {
                self.search = self.input.clone();
            }
        } else {
            match k.key.as_str() {
                "escape" if self.path.is_some() => self.show_sheet(cx),

                _ if self.modal.is_some() => {}
                "left" | "up" => self.step(false, cx),
                "right" | "down" => self.step(true, cx),
                "space" => self.play(cx),
                "a" => self.rate(1, false, cx),
                "r" => self.rate(2, false, cx),
                "f" => self.rate(3, false, cx),
                "u" => self.rate(0, false, cx),
                _ => {}
            }
        }
        cx.notify();
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.edit else { return };
        self.modal_error.clear();
        if field == Field::Search {
            self.edit = None;
            return;
        }
        let val = self
            .input
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .unwrap_or(f64::NAN);
        let (lo, hi) = self.effective();
        match field {
            Field::Max if self.input.is_empty() => self.s.maximum = 0.,
            Field::Max if val.is_finite() && val > 0. => self.s.maximum = val,
            Field::Scale if val.is_finite() && val > 0. => {
                if self.s.mode == 2 {
                    self.s.maximum = 0.;
                }
                self.s.scale = val;
                self.s.mode = 1;
            }
            Field::Black if val.is_finite() && val < hi => self.levels = Some((val, hi)),
            Field::White if val.is_finite() && val > lo => self.levels = Some((lo, val)),
            _ => {
                self.modal_error = "Valor inválido · confira a faixa".into();
                return;
            }
        }
        self.edit = None;
        self.refilter(cx);
        if matches!(field, Field::Black | Field::White) {
            self.process(cx);
        }
    }
}
use panels::*;
impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let mut view = div()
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
            }));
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
            if self.path.is_none() && !self.s.visible.is_empty() {
                let available = width - if self.gallery { 202. } else { 0. };
                view = view.child(self.sheet(((available - 24.) / 196.).max(1.) as usize, cx));
            } else {
                view = view.child(self.status.clone())
            }
        }

        let loaded = !self.s.items.is_empty();
        let filename = self.path.as_deref().map(name).unwrap_or(if loaded {
            "Miniaturas"
        } else {
            "Visualizador FITS"
        });
        let mut top = row()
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
        top = top.child(modal_button(cx, "about", "Sobre", Modal::About));
        let scale = window.scale_factor();
        let controls = row()
            .gap_1()
            .when(
                self.frame.as_ref().is_some_and(|f| f.pattern.is_some()),
                |b| {
                    b.child(btn(
                        cx,
                        "color",
                        if self.color { "Cor" } else { "RAW" },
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
            }));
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
        if self.s.done < self.s.items.len() {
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
        let mut center = div().flex().flex_col().flex_1().min_w_0().child(view);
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
        root = root.child(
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
                        "Role para ampliar   ·   Arraste para mover   ·   Esc para miniaturas"
                            .into()
                    } else if loaded {
                        format!(
                            "{} de {} arquivos visíveis",
                            self.s.visible.len(),
                            self.s.items.len()
                        )
                    } else {
                        "Abra uma pasta para gerar miniaturas".into()
                    }
                } else {
                    self.message.clone()
                })),
        );
        if let Some(modal) = self.modal {
            root = root.child(self.dialog(modal, window, cx));
        }
        root
    }
}
fn main() {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    Application::new().run(move |cx| {
        cx.on_window_closed(|cx| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(1150.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_min_size: Some(size(px(560.), px(380.))),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("AstroLens · Rust".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    focus.focus(window);
                    let mut v = Viewer::new(focus, cx);
                    if let Some(path) = path {
                        v.open(path, cx)
                    }
                    v
                })
            },
        )
        .expect("Falha ao abrir janela");
        cx.activate(true);
    });
}

#[cfg(test)]
mod modal_tests {
    use super::Modal;
    #[test]
    fn dialogs_fit_small_windows_and_have_titles() {
        for modal in [
            Modal::Export,
            Modal::About,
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
