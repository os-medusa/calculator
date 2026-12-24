// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
mod i18n;
mod system_theme;
mod view;

use gpui::{App, AppContext, WindowBackgroundAppearance};
use lawn_calculator::APP_ID;
use lawn_toolkit::ui::{application::Application, geometry::SizeF, window::WindowSpec};
use view::{CalculatorView, HEIGHT, WIDTH};
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-h" | "--help" | "-?"))
    {
        println!("Usage: {APP_ID} [--help | --version]\nMedusa Calculator");
        return;
    }
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "-v" | "--version"))
    {
        println!("{APP_ID} {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.as_slice() == ["--print-desktop-entry"] {
        print!(
            "{}",
            include_str!(concat!(
                env!("OUT_DIR"),
                "/ru.medusium.lawn.Calculator.desktop"
            ))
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
    Application::default()
        .with_id(APP_ID)
        .run(gpui_platform::application(), |cx: &mut App| {
            system_theme::init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let size = SizeF {
                width: WIDTH as f64,
                height: HEIGHT as f64,
            };
            let task = WindowSpec {
                title: i18n::translate(&i18n::locale(), "Calculator").into(),
                size,
                minimum_size: size,
                maximum_size: size,
                appearance: WindowBackgroundAppearance::Blurred,
                ..Default::default()
            }
            .show(cx, |window, cx| {
                cx.new(|cx| CalculatorView::new(window, cx, None)).into()
            });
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
