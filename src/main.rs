// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
mod i18n;
mod view;

use gpui::{
    App, AppContext, Bounds, WindowBackgroundAppearance, WindowBounds, WindowDecorations,
    WindowOptions, px, size,
};
use view::{CalculatorView, HEIGHT, WIDTH};
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-h" | "--help" | "-?"))
    {
        println!("Usage: cutefish-calculator [--help | --version]\nMedusa Calculator");
        return;
    }
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-v" | "--version"))
    {
        println!("cutefish-calculator {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.as_slice() == ["--print-desktop-entry"] {
        print!(
            "{}",
            include_str!(concat!(env!("OUT_DIR"), "/calculator.desktop"))
        );
        return;
    }
    #[cfg(feature = "capture")]
    if args.first().is_some_and(|arg| arg == "--capture") {
        let path = args.get(1).expect("--capture PATH [--dark]");
        view::capture(path, args.iter().any(|arg| arg == "--dark"));
        return;
    }
    if !args.is_empty() {
        eprintln!("Unknown option: {}", args[0]);
        std::process::exit(1);
    }
    gpui_platform::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        let task = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(WIDTH), px(HEIGHT))),
                window_background: WindowBackgroundAppearance::Blurred,
                window_decorations: Some(WindowDecorations::Client),
                titlebar: None,
                is_resizable: false,
                app_id: Some("cutefish-calculator".into()),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title(i18n::translate(&i18n::locale(), "Calculator"));
                cx.new(|cx| CalculatorView::new(window, cx, None))
            },
        );
        cx.spawn(async move |cx: &mut gpui::AsyncApp| {
            if let Err(e) = task.await {
                eprintln!("Cannot open calculator: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}
