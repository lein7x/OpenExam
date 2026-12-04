//! OpenExam — Rust + GPUI rewrite of the local-first exam library.

use std::path::PathBuf;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, point, px, size,
};

use openexam::{OpenExamApp, text_input};

fn main() {
    let mut initial: Option<PathBuf> = None;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--db" if i + 1 < args.len() => {
                initial = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--help" | "-h" => {
                println!("openexam [--db <path-to-leinexam.db>]");
                return;
            }
            _ => i += 1,
        }
    }

    Application::new().run(move |cx: &mut App| {
        cx.bind_keys(text_input::bind_keys());

        let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
        let window = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("OpenExamApp".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(18.), px(18.))),
                    }),
                    window_background: if cfg!(target_os = "macos") {
                        WindowBackgroundAppearance::Blurred
                    } else {
                        WindowBackgroundAppearance::Opaque
                    },
                    window_min_size: Some(size(px(1080.), px(680.))),
                    app_id: Some("dev.lein.openexam".into()),
                    ..Default::default()
                },
                move |_window, cx| cx.new(|cx| OpenExamApp::new(cx, initial.clone())),
            )
            .expect("failed to open OpenExamApp window");

        window
            .update(cx, |_, window, _| {
                window.activate_window();
            })
            .ok();
        cx.activate(true);
    });
}
