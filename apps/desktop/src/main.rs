#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod viewer;

use std::path::PathBuf;

use gpui::{prelude::*, *};
use viewer::Viewer;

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
                    title: Some("AstroLens".into()),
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
