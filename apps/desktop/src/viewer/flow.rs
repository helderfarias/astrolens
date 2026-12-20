use super::*;
use astrolens_core::session::{Discovery, discover, export_tree};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[derive(Default)]
pub struct Item {
    pub path: PathBuf,
    pub q: Quality,
    pub error: String,
    pub thumb: Option<PathBuf>,
}

#[derive(Default)]
pub struct Session {
    pub items: Vec<Item>,
    pub index: usize,
    pub done: usize,
    pub hits: usize,

    pub root: PathBuf,
    pub review: SessionReviews,
    pub rating: usize,
    pub quality: usize,
    pub metric: usize,

    pub mode: usize,
    pub scale: f64,
    pub maximum: f64,
    pub cutoff: f64,
    pub center: f64,
    pub automatic: f64,

    pub visible: Vec<usize>,
    pub sorted: Vec<usize>,
    pub descending: bool,

    pub play: bool,
    pub include: bool,
    pub all: bool,
    pub categories: [bool; 4],

    pub scroll: UniformListScrollHandle,
}

impl Session {
    pub fn relative<'a>(&self, path: &'a std::path::Path) -> &'a str {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_str()
            .unwrap_or("Caminho inválido")
    }

    pub fn value(&self, i: usize) -> f64 {
        let q = self.items[i].q;
        if self.metric != 0 {
            return q.metrics[self.metric];
        }

        self.width(i)
    }

    pub fn width(&self, i: usize) -> f64 {
        let q = self.items[i].q;
        q.metrics[0]
            * match self.mode {
                0 => q.scale,
                1 => self.scale,
                _ => 1.,
            }
    }

    pub fn unit(&self) -> &'static str {
        if self.mode == 2 {
            "px"
        } else {
            "″"
        }
    }

    pub fn high(&self, i: usize) -> bool {
        self.cutoff > 0. && self.width(i) > self.cutoff
    }

    pub fn rebuild(&mut self) {
        (self.center, self.automatic) = limits((0..self.done).map(|i| self.width(i)).collect());
        self.cutoff = if self.maximum > 0. {
            self.maximum
        } else {
            self.automatic
        };
        self.visible = (0..self.items.len())
            .filter(|&i| {
                let item = &self.items[i];
                (self.rating == 0 || self.review.state(&item.path) + 1 == self.rating)
                    && match self.quality {
                        1 => self.high(i),
                        2 => {
                            self.cutoff > 0.
                                && self.width(i) > 0.
                                && !self.high(i)
                                && !item.q.trail()
                        }
                        3 => i < self.done && self.width(i) == 0.,
                        4 => item.q.trail(),
                        _ => true,
                    }
            })
            .collect();
        let mut order: Vec<_> = (0..self.items.len()).collect();
        order.sort_by(|&i, &j| {
            let missing = |i| i >= self.done || (self.metric == 0 && self.value(i) == 0.);
            let cmp = self.value(i).total_cmp(&self.value(j));
            missing(i)
                .cmp(&missing(j))
                .then(if self.descending {
                    cmp.reverse()
                } else {
                    cmp
                })
        });
        self.sorted = order;
    }

    pub fn targets(&self, batch: bool) -> Vec<PathBuf> {
        self.items
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                if batch {
                    (self.all || self.visible.binary_search(i).is_ok())
                        && (self.include || !t.q.trail())
                } else {
                    self.categories[self.review.state(&t.path)]
                }
            })
            .map(|(_, t)| t.path.clone())
            .collect()
    }
}

impl Viewer {
    pub fn open(&mut self, input: PathBuf, cx: &mut Context<Self>) {
        self.message = "Buscando arquivos FITS…".into();
        self.session.play = false;
        cx.notify();
        // Replacing the task drops the previous continuation on a newer open.
        self.discovery = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    discover(&input).map(|found| {
                        let (review, errors) = SessionReviews::open(&found.paths);
                        (found, review, errors)
                    })
                })
                .await;
            let _ = this.update(cx, |v, cx| {
                match result {
                    Ok((found, review, errors)) => v.start_session(found, review, errors, cx),
                    Err(e) => v.message = e.to_string(),
                }
                cx.notify();
            });
        }));
    }

    fn start_session(
        &mut self,
        found: Discovery,
        review: SessionReviews,
        errors: usize,
        cx: &mut Context<Self>,
    ) {
        let Discovery {
            root,
            folder,
            paths,
            index,
            skipped,
        } = found;
        self.generation += 1;
        self.clock += 1;
        self.close_modal();
        self.edit = None;
        self.message.clear();
        self.reset();
        self.thumbs = Thumbnails::new(cx);
        if skipped > 0 || errors > 0 {
            self.message = format!("{skipped} entradas inacessíveis · {errors} pastas sem triagem");
        }
        self.session = Session {
            root,
            items: paths
                .iter()
                .map(|p| Item {
                    path: p.clone(),
                    ..Default::default()
                })
                .collect(),
            review,
            index,
            all: true,
            scale: 1.,
            ..Default::default()
        };
        self.session.rebuild();
        if folder {
            self.gallery = true;
            self.show_sheet(cx);
        } else {
            self.select(index, cx);
        }

        if folder && std::env::var_os("ASTROLENS_ANALYSIS_SMOKE").is_some() {
            self.modal = Some(Modal::Analysis);
            self.analyze(cx);
        }

        let generation = self.generation;
        cx.spawn(async move |this, cx| {
            for (i, path) in paths.into_iter().enumerate() {
                let result = cx
                    .background_executor()
                    .spawn(async move { astrolens_core::cache::preview(&path) })
                    .await;
                if !this
                    .update(cx, |v, cx| {
                        if v.generation != generation {
                            return false;
                        }

                        let s = &mut v.session;

                        match result {
                            Ok(cached) => {
                                s.hits += usize::from(cached.hit);
                                s.items[i].q = cached.quality;
                                s.items[i].thumb = Some(cached.png);
                            }
                            Err(e) => s.items[i].error = e.to_string(),
                        }
                        s.done = i + 1;
                        if s.done == s.items.len()
                            && s.mode == 0
                            && s.items.iter().all(|t| t.q.scale <= 0.)
                        {
                            s.mode = 2;
                        }

                        v.refilter(cx);
                        if cfg!(debug_assertions)
                            && folder
                            && v.session.done == v.session.items.len()
                            && std::env::var_os("ASTROLENS_SCAN_SMOKE").is_some()
                        {
                            assert!(
                                v.frame.is_none()
                                    && v.texture.is_none()
                                    && v.path.is_none()
                                    && !v.busy
                            );
                            eprintln!(
                                "Miniaturas {} / {}, sem imagem aberta · {} em cache",
                                v.session
                                    .items
                                    .iter()
                                    .filter(|t| t.thumb.is_some())
                                    .count(),
                                v.session.done,
                                v.session.hits
                            );
                            cx.quit();
                        }

                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn show_sheet(&mut self, cx: &mut Context<Self>) {
        self.session.play = false;
        self.clear_image(cx);
        self.reset();
        self.status = "Selecione uma miniatura para abrir a imagem".into();
        cx.notify();
    }

    fn clear_image(&mut self, cx: &mut Context<Self>) {
        // A running decode may finish, but it must not publish into a new folder.
        self.pending = self.busy;
        self.path = None;
        self.frame = None;
        self.pixel.clear();
        self.drag = None;
        if let Some(img) = self.texture.take() {
            release_image(img, cx);
        }
    }

    pub fn refilter(&mut self, cx: &mut Context<Self>) {
        self.session.rebuild();
        if self.session.visible.is_empty()
            || self.path.is_some() && !self.session.visible.contains(&self.session.index)
        {
            self.session.play = false;
            self.clear_image(cx);
        }

        if self.path.is_none() {
            self.status = if self.session.visible.is_empty() {
                "Nenhuma exposição neste filtro"
            } else {
                "Selecione uma miniatura para abrir a imagem"
            }
            .into();
        }
    }

    pub fn select(&mut self, i: usize, cx: &mut Context<Self>) {
        if i >= self.session.items.len() {
            return;
        }

        self.session.index = i;
        self.drag = None;
        if let Ok(pos) = self.session.visible.binary_search(&i) {
            self.session
                .scroll
                .scroll_to_item(pos, ScrollStrategy::Center);
        }

        self.path = Some(self.session.items[i].path.clone());
        self.frame = None;
        self.pixel.clear();
        if !self.locked {
            self.levels = None;
            self.auto = true;
        }

        if let Some(old) = self.texture.take() {
            release_image(old, cx);
        }

        self.process(cx);
    }

    pub fn step(&mut self, next: bool, cx: &mut Context<Self>) {
        let idx = if self.path.is_none() {
            if next {
                self.session.visible.first()
            } else {
                self.session.visible.last()
            }
        } else if next {
            self.session
                .visible
                .iter()
                .find(|&&i| i > self.session.index)
        } else {
            self.session
                .visible
                .iter()
                .rev()
                .find(|&&i| i < self.session.index)
        };
        if let Some(&i) = idx {
            self.select(i, cx);
        } else {
            self.session.play = false;
            cx.notify();
        }
    }

    pub fn play(&mut self, cx: &mut Context<Self>) {
        self.session.play = !self.session.play;
        self.clock += 1;
        let clock = self.clock;
        if !self.session.play {
            return;
        }

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(1))
                    .await;
                if !this
                    .update(cx, |v, cx| {
                        if !v.session.play || v.clock != clock {
                            return false;
                        }

                        if !v.busy {
                            v.step(true, cx);
                        }

                        v.session.play
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn rate(&mut self, rating: usize, batch: bool, cx: &mut Context<Self>) {
        let paths = if batch {
            self.session.targets(true)
        } else {
            let Some(path) = self.path.clone() else {
                return;
            };
            vec![path]
        };

        match self.session.review.save(&paths, rating) {
            Ok(()) => {
                self.message = format!("{} · {}", LABELS[rating], paths.len());
                self.refilter(cx);
                self.close_modal();
            }
            Err(e) if batch => self.modal_error = e.to_string(),
            Err(e) => self.message = e.to_string(),
        }

        cx.notify();
    }

    pub fn choose(&mut self, folder: bool, copy: bool, cx: &mut Context<Self>) {
        let paths = if copy {
            self.session.targets(false)
        } else {
            vec![]
        };
        if copy && paths.is_empty() {
            self.modal_error = "Escolha uma categoria com arquivos".into();
            return;
        }

        let root = self.session.root.clone();
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: Some(
                if copy {
                    "Exportar"
                } else {
                    "Abrir"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(selection))) = picker.await else {
                return;
            };
            let Some(dir) = selection.first().cloned() else {
                return;
            };
            if !copy {
                let _ = this.update(cx, |v, cx| v.open(dir, cx));
                return;
            }

            let cancel = Arc::new(AtomicBool::new(false));
            let flag = cancel.clone();
            if !this
                .update(cx, |v, cx| {
                    if v.exporting.is_some() {
                        return false;
                    }

                    v.exporting = Some(cancel);
                    v.close_modal();
                    v.message = format!("Exportando {} arquivos…", paths.len());
                    cx.notify();
                    true
                })
                .unwrap_or(false)
            {
                return;
            }

            let progress = this.clone();
            let mut ui = cx.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            let total = paths.len();
            let job = cx.background_executor().spawn(async move {
                export_tree(&paths, &root, &dir, &flag, |n| {
                    let _ = tx.send(n);
                })
            });

            loop {
                ui.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                match rx.try_recv() {
                    Ok(n) => {
                        let n = rx.try_iter().last().unwrap_or(n);
                        let _ = progress.update(&mut ui, |v, cx| {
                            v.message = format!("Exportando {n}/{total}");
                            cx.notify();
                        });
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => continue,
                    Err(_) => break,
                }
            }

            let msg = job.await;
            let _ = this.update(cx, |v, cx| {
                v.exporting = None;
                v.message = msg;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn cancel(&mut self) {
        if let Some(flag) = &self.exporting {
            flag.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Item, PathBuf, Session};

    #[test]
    fn trails_and_selection_are_independent() {
        let mut s = Session {
            done: 4,
            maximum: 3.,
            mode: 2,
            items: (0..4)
                .map(|i| Item {
                    path: PathBuf::from(format!("light{i}.fit")),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };

        for (t, value) in s.items.iter_mut().zip([2., 3., 4., 0.]) {
            t.q.metrics[0] = value;
        }
        s.items[0].q.aligned = 3;
        s.items[0].q.sources = 8;
        s.quality = 2;
        s.rebuild();
        assert_eq!(s.visible, [1]);
        assert_eq!(s.sorted, [0, 1, 2, 3]);
        assert_eq!(s.targets(true), [PathBuf::from("light1.fit")]);
        s.all = true;
        assert_eq!(s.targets(true).len(), 3);
        s.include = true;
        assert_eq!(s.targets(true).len(), 4);
        s.categories[0] = true;
        assert_eq!(s.targets(false).len(), 4);

        for (quality, expected) in [(1, 2), (3, 3), (4, 0)] {
            s.quality = quality;
            s.rebuild();
            assert_eq!(s.visible, [expected]);
        }
        s.mode = 1;
        s.scale = 0.78;
        s.descending = true;
        s.rebuild();
        assert_eq!(s.sorted, [2, 1, 0, 3]);
        assert!((s.width(0) - 1.56).abs() < 1e-10);
    }
}
