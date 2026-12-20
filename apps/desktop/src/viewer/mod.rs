mod analysis;
mod controls;
mod dialogs;
mod flow;
mod gallery;
mod inspector;
mod layout;
mod planner;
use astrolens_core::snr::Inputs;

use astrolens_core::{
    Exposure,
    quality::{Quality, limits},
    session::{LABELS, SessionReviews},
};
use controls::*;
use dialogs::{Field, Modal};
use flow::Session;
use gallery::Thumbnails;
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

pub(super) struct Viewer {
    focus: FocusHandle,
    thumbs: Entity<Thumbnails>,
    session: Session,

    modal: Option<Modal>,
    notice_page: usize,
    modal_error: String,
    edit: Option<Field>,
    analysis: analysis::Analysis,
    plan: Inputs,
    input: String,
    search: String,

    discovery: Option<Task<()>>,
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
    pub(super) fn new(focus: FocusHandle, cx: &mut App) -> Self {
        Self {
            focus,
            thumbs: Thumbnails::new(cx),
            session: Session::default(),

            modal: None,
            notice_page: 0,
            modal_error: String::new(),
            edit: None,
            analysis: Default::default(),
            plan: Inputs::default(),
            input: String::new(),
            search: String::new(),

            discovery: None,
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
        self.analysis = Default::default();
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
        let Some(field) = self.edit else {
            return;
        };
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
        if field == Field::Goal {
            if val.is_finite() && val > 0. {
                self.analysis.goal = val;
                self.edit = None;
            } else {
                self.modal_error = "Informe uma meta positiva.".into();
            }
            return;
        }
        if let Field::Plan(key) = field {
            if !val.is_finite() {
                self.modal_error = "Digite um número válido.".into();
                return;
            }
            *key.value(&mut self.plan) = Some(val);
            self.edit = None;
            return;
        }
        let (lo, hi) = self.effective();

        match field {
            Field::Max if self.input.is_empty() => self.session.maximum = 0.,
            Field::Max if val.is_finite() && val > 0. => self.session.maximum = val,
            Field::Scale if val.is_finite() && val > 0. => {
                if self.session.mode == 2 {
                    self.session.maximum = 0.;
                }

                self.session.scale = val;
                self.session.mode = 1;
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
