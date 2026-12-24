// SPDX-License-Identifier: BSD-3-Clause
//! Follow the original Cutefish Appearance service through Lawn Toolkit.
use gpui::{App, Global, WindowAppearance};
use lawn_toolkit::{
    base::dbus::{Bus, Connection},
    ui::{
        appearance::{AppearanceWatcher, theme_from_properties},
        theme::Theme,
    },
};
#[derive(Default)]
struct Source {
    cutefish: bool,
}
impl Global for Source {}
fn platform_theme(appearance: WindowAppearance) -> Theme {
    if matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    ) {
        Theme::dark()
    } else {
        Theme::light()
    }
}
pub fn init(cx: &mut App) {
    cx.set_global(Source::default());
    Theme::set_current(platform_theme(cx.window_appearance()), cx);
    // The existing toolkit watcher owns all D-Bus subscriptions and parsing.
    // Never block opening a window if the session service is absent.
    cx.spawn(async move |cx| {
        let Ok(bus) = Connection::open(Bus::Session).await else {
            return;
        };
        let Ok(watcher) = AppearanceWatcher::new(&bus).await else {
            return;
        };
        while let Ok(properties) = watcher.wait_for_settings().await {
            cx.update(|cx| {
                cx.global_mut::<Source>().cutefish = true;
                Theme::set_current(theme_from_properties(Theme::current(cx), &properties), cx);
            });
        }
    })
    .detach();
}
pub fn platform_changed(appearance: WindowAppearance, cx: &mut App) {
    if cx
        .try_global::<Source>()
        .is_some_and(|source| !source.cutefish)
    {
        Theme::set_current(platform_theme(appearance), cx);
    }
}
