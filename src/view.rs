// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
use crate::i18n::{locale, translate};
use cutefish_calculator::calculator::{BACKSPACE, CLEAR, Calculator};
use gpui::{prelude::*, *};
use std::collections::BTreeMap;
pub const WIDTH: f32 = 280.;
const DIAMETER: f32 = WIDTH / (4. + 3. * 31. / 216. + 2. * 58. / 216.);
const GAP: f32 = DIAMETER * 31. / 216.;
const MARGIN: f32 = DIAMETER * 58. / 216.;
pub const HEIGHT: f32 = 500.;
const KEYS: [&str; 20] = [
    CLEAR, "%", BACKSPACE, "÷", "7", "8", "9", "×", "4", "5", "6", "−", "1", "2", "3", "+", "00",
    "0", ".", "=",
];
const ACCENT: u32 = 0x1a76ff;
fn glyph(key: &str) -> Option<(&'static [u8], f32)> {
    Some(match key {
        BACKSPACE => (include_bytes!("../icons/backspace.svg"), 0.38),
        "÷" => (include_bytes!("../icons/divide.svg"), 0.34),
        "×" => (include_bytes!("../icons/multiply.svg"), 0.34),
        "−" => (include_bytes!("../icons/minus.svg"), 0.34),
        "+" => (include_bytes!("../icons/plus.svg"), 0.34),
        "=" => (include_bytes!("../icons/equals.svg"), 0.34),
        _ => return None,
    })
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    App,
    Edit,
    Window,
}
#[derive(Clone, Copy)]
enum Command {
    About,
    Hide,
    Quit,
    Copy,
    Paste,
    ClearHistory,
    Minimize,
}
impl Command {
    fn message(self) -> &'static str {
        match self {
            Self::About => "About Calculator",
            Self::Hide => "Hide Calculator",
            Self::Quit => "Quit Calculator",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::ClearHistory => "Clear History",
            Self::Minimize => "Minimize",
        }
    }
}
pub struct CalculatorView {
    calculator: Calculator,
    focus: FocusHandle,
    held: BTreeMap<String, &'static str>,
    scroll: ScrollHandle,
    menu: Option<Menu>,
    about: bool,
    locale: String,
    forced_dark: Option<bool>,
    _subscriptions: Vec<Subscription>,
}
impl CalculatorView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, forced_dark: Option<bool>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let subscriptions = vec![
            cx.observe_window_activation(window, |s, w, cx| {
                if !w.is_window_active() {
                    s.held.clear();
                    s.menu = None;
                }
                cx.notify();
            }),
            cx.observe_window_appearance(window, |_, _, cx| cx.notify()),
        ];
        Self {
            calculator: Calculator::default(),
            focus,
            held: BTreeMap::new(),
            scroll: ScrollHandle::new(),
            menu: None,
            about: false,
            locale: locale(),
            forced_dark,
            _subscriptions: subscriptions,
        }
    }
    fn tr(&self, id: &'static str) -> &'static str {
        translate(&self.locale, id)
    }
    fn press(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.calculator.history().len();
        self.calculator.press(key);
        if count != self.calculator.history().len() {
            self.scroll.scroll_to_bottom();
        }
        self.focus.focus(window, cx);
        self.menu = None;
        cx.notify();
    }
    fn command(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        match cmd {
            Command::About => self.about = true,
            Command::Hide | Command::Minimize => window.minimize_window(),
            Command::Quit => cx.quit(),
            Command::Copy => {
                if !self.calculator.expression().is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.calculator.expression().to_owned(),
                    ));
                }
            }
            Command::Paste => {
                let task = cx.read_from_clipboard_async();
                cx.spawn_in(window, async move |this, cx| {
                    if let Ok(Some(item)) = task.await
                        && let Some(text) = item.text()
                    {
                        let _ = this.update(cx, |s, cx| {
                            s.calculator.paste(&text);
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Command::ClearHistory => self.calculator.clear_history(),
        }
        cx.notify();
    }
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        let m = k.modifiers;
        if m.control && !m.alt && !m.platform {
            let command = match k.key.as_str() {
                "c" => Some(Command::Copy),
                "v" => Some(Command::Paste),
                "q" => Some(Command::Quit),
                _ => None,
            };
            if let Some(cmd) = command {
                if !event.is_held {
                    self.command(cmd, window, cx);
                }
                cx.stop_propagation();
            }
            return;
        }
        if m.control || m.alt || m.platform {
            return;
        }
        if self.about || self.menu.is_some() {
            if k.key == "escape" {
                self.about = false;
                self.menu = None;
                cx.notify();
                cx.stop_propagation();
            }
            return;
        }
        let key = if event.is_held {
            self.held.get(&k.key).copied().filter(|s| *s == BACKSPACE)
        } else {
            keypad_key(k)
        };
        if let Some(key) = key {
            self.held.insert(k.key.clone(), key);
            self.press(key, window, cx);
            cx.stop_propagation();
        }
    }
    fn key_up(&mut self, event: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.held.remove(&event.keystroke.key).is_some() {
            cx.notify();
            cx.stop_propagation();
        }
    }
    fn key_button(
        &self,
        key: &'static str,
        dark: bool,
        active: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let op = matches!(key, CLEAR | BACKSPACE | "%" | "÷" | "×" | "−" | "+");
        let (base, edge, hover, pressed, text) = if key == "=" {
            if !active {
                if dark {
                    (0x6e6e6e, 0x8a8a8a, 0x6e6e6e, 0x6e6e6e, 0xffffff)
                } else {
                    (0xb8b8b8, 0xcdcdcd, 0xb8b8b8, 0xb8b8b8, 0xffffff)
                }
            } else {
                (ACCENT, 0x4794ff, 0x3b87ff, 0x1466db, 0xffffff)
            }
        } else if op {
            if dark {
                (0x272727, 0x3a3a3a, 0x323232, 0x404040, 0xffffff)
            } else {
                (0xebebeb, 0xf5f5f5, 0xe4e4e4, 0xd8d8d8, 0x323238)
            }
        } else if dark {
            (0x5a5a5a, 0x7a7a7a, 0x656565, 0x757575, 0xffffff)
        } else {
            (0xf7f7f7, 0xfcfcfc, 0xefefef, 0xe3e3e3, 0x323238)
        };
        let label = if key == CLEAR {
            if self.calculator.expression().is_empty() {
                "AC"
            } else {
                "C"
            }
        } else {
            key
        };
        let down = self.held.values().any(|&v| v == key);
        div()
            .id(SharedString::from(format!("key:{key}")))
            .size(px(DIAMETER))
            .rounded(px(DIAMETER / 2.))
            .border_1()
            .border_color(rgb(edge))
            .bg(rgb(if down { pressed } else { base }))
            .shadow(vec![
                BoxShadow::new(
                    px(0.),
                    px(DIAMETER * if key == "=" { 0.07 } else { 0.04 }),
                    if key == "=" && active {
                        rgba(0x1a76ff55).into()
                    } else if dark {
                        rgba(0x00000000).into()
                    } else {
                        rgba(0x00000012).into()
                    },
                )
                .blur_radius(px(DIAMETER * 0.10)),
            ])
            .hover(move |s| s.bg(rgb(hover)))
            .active(move |s| s.bg(rgb(pressed)))
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .text_color(rgb(text))
            .text_size(px(DIAMETER * 0.36))
            .child(if let Some((data, scale)) = glyph(key) {
                svg()
                    .data(data)
                    .size(px(DIAMETER * scale))
                    .text_color(rgb(text))
                    .into_any_element()
            } else {
                label.into_any_element()
            })
            .on_click(cx.listener(move |s, _, w, cx| s.press(key, w, cx)))
    }
}
fn keypad_key(k: &Keystroke) -> Option<&'static str> {
    match k.key.as_str() {
        "enter" | "return" | "kp_enter" => return Some("="),
        "backspace" => return Some(BACKSPACE),
        "escape" | "delete" => return Some(CLEAR),
        _ => {}
    }
    let s = k.key_char.as_deref().unwrap_or(&k.key);
    Some(match s {
        "0" => "0",
        "1" => "1",
        "2" => "2",
        "3" => "3",
        "4" => "4",
        "5" => "5",
        "6" => "6",
        "7" => "7",
        "8" => "8",
        "9" => "9",
        "." | "," => ".",
        "*" | "x" | "X" | "×" => "×",
        "/" | "÷" => "÷",
        "-" | "−" => "−",
        "+" => "+",
        "%" => "%",
        "=" => "=",
        _ => return None,
    })
}
impl Render for CalculatorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.forced_dark.unwrap_or(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        let bg = rgba(if dark { 0x000000f2 } else { 0xe8e8e8f2 });
        let fg = rgb(if dark { 0xffffff } else { 0x323238 });
        let muted = rgb(if dark { 0x888888 } else { 0x64646e });
        let surface = rgb(if dark { 0x2c2c2d } else { 0xffffff });
        let highlight = rgb(if dark { 0x454545 } else { 0xe7e7e7 });
        let control = |symbol: &'static str| {
            div()
                .size(px(20.))
                .rounded(px(10.))
                .border_1()
                .border_color(rgb(if dark { 0x454545 } else { 0xd0d0d0 }))
                .bg(rgb(if dark { 0x303030 } else { 0xf7f7f7 }))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.))
                .child(symbol)
        };
        let header = div()
            .h(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .px(px(12.))
            .gap(px(6.))
            .child(
                control("×")
                    .id("close")
                    .hover(move |s| s.bg(rgb(0xff5f57)))
                    .cursor_pointer()
                    .on_click(cx.listener(|s, _, w, cx| s.command(Command::Quit, w, cx))),
            )
            .child(
                control("−")
                    .id("minimize")
                    .hover(move |s| s.bg(highlight))
                    .cursor_pointer()
                    .on_click(cx.listener(|s, _, w, cx| s.command(Command::Minimize, w, cx))),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13.))
                    .child(self.tr("Calculator"))
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move()),
            )
            .child(
                div()
                    .id("menu")
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .hover(move |s| s.bg(highlight))
                    .cursor_pointer()
                    .child("≡")
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.menu = if s.menu.is_some() {
                            None
                        } else {
                            Some(Menu::App)
                        };
                        cx.notify();
                    })),
            );
        let history = div()
            .id("history")
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .min_h_full()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .px(px(12.))
                    .children(self.calculator.history().iter().map(|entry| {
                        div()
                            .h(px(38.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_end()
                            .child(
                                div()
                                    .w_full()
                                    .text_right()
                                    .whitespace_nowrap()
                                    .text_ellipsis_middle()
                                    .overflow_hidden()
                                    .text_color(muted)
                                    .text_size(px(12.))
                                    .child(entry.clone()),
                            )
                    })),
            );
        let expression = div()
            .h(px(40.))
            .flex_shrink_0()
            .px(px(12.))
            .flex()
            .items_center()
            .justify_end()
            .child(
                div()
                    .id("expression")
                    .w_full()
                    .text_size(px(20.))
                    .whitespace_nowrap()
                    .text_ellipsis_start()
                    .overflow_hidden()
                    .text_right()
                    .child(self.calculator.expression().to_owned()),
            );
        let keypad = div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .py(px(MARGIN))
            .items_center()
            .flex_shrink_0()
            .children(KEYS.chunks(4).map(|row| {
                div().flex().gap(px(GAP)).children(row.iter().map(|&key| {
                    self.key_button(
                        key,
                        dark,
                        window.is_window_active() || self.forced_dark.is_some(),
                        cx,
                    )
                }))
            }));
        let mut root = div()
            .id("calculator")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .overflow_hidden()
            .rounded(px(14.))
            .bg(bg)
            .text_color(fg)
            .flex()
            .flex_col()
            .on_key_down(cx.listener(Self::key_down))
            .on_key_up(cx.listener(Self::key_up))
            .child(header)
            .child(history)
            .child(expression)
            .child(keypad);
        if let Some(menu) = self.menu {
            let menu_rows: &[Command] = match menu {
                Menu::App => &[Command::About, Command::Hide, Command::Quit],
                Menu::Edit => &[Command::Copy, Command::Paste, Command::ClearHistory],
                Menu::Window => &[Command::Minimize],
            };
            let tabs = div().h(px(28.)).flex().gap(px(3.)).children(
                [
                    (Menu::App, "Calculator"),
                    (Menu::Edit, "Edit"),
                    (Menu::Window, "Window"),
                ]
                .map(|(m, title)| {
                    div()
                        .id(title)
                        .px(px(5.))
                        .py(px(5.))
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .when(menu == m, |s| s.bg(highlight))
                        .cursor_pointer()
                        .child(self.tr(title))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.menu = Some(m);
                            cx.notify();
                        }))
                }),
            );
            let rows = div()
                .flex()
                .flex_col()
                .children(menu_rows.iter().copied().map(|cmd| {
                    let enabled = match cmd {
                        Command::Copy => !self.calculator.expression().is_empty(),
                        Command::ClearHistory => !self.calculator.history().is_empty(),
                        _ => true,
                    };
                    div()
                        .id(cmd.message())
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .px(px(10.))
                        .rounded(px(5.))
                        .text_size(px(13.))
                        .child(self.tr(cmd.message()))
                        .when(!enabled, |s| s.text_color(muted))
                        .when(enabled, |s| {
                            s.cursor_pointer()
                                .hover(move |s| s.bg(highlight))
                                .on_click(cx.listener(move |s, _, w, cx| s.command(cmd, w, cx)))
                        })
                }));
            root = root.child(
                div()
                    .absolute()
                    .top(px(40.))
                    .right(px(8.))
                    .w(px(252.))
                    .p(px(6.))
                    .rounded(px(10.))
                    .bg(surface)
                    .shadow_lg()
                    .child(tabs)
                    .child(rows)
                    .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                        s.menu = None;
                        cx.notify();
                    })),
            );
        }
        if self.about {
            root = root.child(
                div()
                    .absolute()
                    .size_full()
                    .bg(rgba(0x00000060))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px(234.))
                            .rounded(px(12.))
                            .bg(surface)
                            .p(px(16.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(12.))
                            .child(div().text_size(px(20.)).child(self.tr("Calculator")))
                            .child(self.tr("A simple calculator"))
                            .child(env!("CARGO_PKG_VERSION"))
                            .child(
                                div()
                                    .id("about-close")
                                    .px(px(16.))
                                    .py(px(6.))
                                    .rounded(px(6.))
                                    .bg(highlight)
                                    .cursor_pointer()
                                    .child("OK")
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.about = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }
        root
    }
}
#[cfg(feature = "capture")]
pub fn capture(path: &str, dark: bool) {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_text_system(),
        std::sync::Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    let handle = cx
        .open_window(size(px(WIDTH), px(HEIGHT)), |w, cx| {
            cx.new(|cx| CalculatorView::new(w, cx, Some(dark)))
        })
        .expect("open headless window");
    cx.update_window(handle.into(), |view, w, cx| {
        let entity = view.downcast::<CalculatorView>().unwrap();
        entity.update(cx, |s, cx| {
            for k in ["1", "÷", "3", "=", "×", "3", "=", "1", "2", "+", "3", "4"] {
                s.press(k, w, cx);
            }
        });
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.capture_screenshot(handle.into())
        .expect("capture screenshot")
        .save(path)
        .expect("save image");
}

#[cfg(all(test, feature = "capture"))]
mod tests {
    use super::*;
    fn fixture() -> (HeadlessAppContext, AnyWindowHandle) {
        let mut cx = HeadlessAppContext::new(gpui_platform::current_text_system());
        let handle = cx
            .open_window(size(px(WIDTH), px(HEIGHT)), |w, cx| {
                cx.new(|cx| {
                    let mut view = CalculatorView::new(w, cx, Some(false));
                    view.locale = "en".into();
                    view
                })
            })
            .unwrap();
        let h = handle.into();
        draw(&mut cx, h);
        (cx, h)
    }
    fn draw(cx: &mut HeadlessAppContext, h: AnyWindowHandle) {
        cx.run_until_parked();
        cx.update_window(h, |_, w, cx| {
            w.draw(cx).clear(cx);
        })
        .unwrap();
    }
    fn state(
        cx: &mut HeadlessAppContext,
        h: AnyWindowHandle,
    ) -> (String, usize, Vec<&'static str>) {
        cx.update_window(h, |v, _, cx| {
            let entity = v.downcast::<CalculatorView>().unwrap();
            let s = entity.read(cx);
            (
                s.calculator.expression().to_owned(),
                s.calculator.history().len(),
                s.held.values().copied().collect(),
            )
        })
        .unwrap()
    }
    fn down(cx: &mut HeadlessAppContext, h: AnyWindowHandle, key: &'static str, held: bool) {
        let key = Keystroke::parse(key).unwrap();
        cx.update_window(h, |_, w, cx| {
            w.dispatch_event(
                KeyDownEvent {
                    keystroke: key,
                    is_held: held,
                    prefer_character_input: false,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        draw(cx, h);
    }
    fn up(cx: &mut HeadlessAppContext, h: AnyWindowHandle, key: &'static str) {
        cx.update_window(h, |_, w, cx| {
            w.dispatch_event(
                KeyUpEvent {
                    keystroke: Keystroke::parse(key).unwrap(),
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        draw(cx, h);
    }
    fn key(cx: &mut HeadlessAppContext, h: AnyWindowHandle, k: &'static str) {
        down(cx, h, k, false);
        up(cx, h, k);
    }
    fn click(cx: &mut HeadlessAppContext, h: AnyWindowHandle, x: f32, y: f32) {
        let position = point(px(x), px(y));
        let modifiers = Modifiers::default();
        let button = MouseButton::Left;
        cx.update_window(h, |_, w, cx| {
            w.dispatch_event(
                MouseMoveEvent {
                    position,
                    modifiers,
                    pressed_button: None,
                }
                .to_platform_input(),
                cx,
            );
            w.dispatch_event(
                MouseDownEvent {
                    position,
                    modifiers,
                    button,
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
            w.dispatch_event(
                MouseUpEvent {
                    position,
                    modifiers,
                    button,
                    click_count: 1,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        draw(cx, h);
    }
    #[::core::prelude::v1::test]
    fn key_events_and_repeat() {
        let (mut cx, h) = fixture();
        down(&mut cx, h, "7", false);
        assert_eq!(state(&mut cx, h).0, "7");
        assert_eq!(state(&mut cx, h).2, ["7"]);
        down(&mut cx, h, "7", true);
        assert_eq!(state(&mut cx, h).0, "7");
        up(&mut cx, h, "7");
        assert!(state(&mut cx, h).2.is_empty());
        for k in ["*", "6", "enter"] {
            key(&mut cx, h, k);
        }
        assert_eq!(state(&mut cx, h).0, "42");
        down(&mut cx, h, "backspace", false);
        down(&mut cx, h, "backspace", true);
        assert_eq!(state(&mut cx, h).0, "");
        up(&mut cx, h, "backspace");
        key(&mut cx, h, "5");
        key(&mut cx, h, "ctrl-1");
        key(&mut cx, h, "a");
        assert_eq!(state(&mut cx, h).0, "5");
        key(&mut cx, h, "escape");
        assert_eq!(state(&mut cx, h).0, "");
    }
    #[::core::prelude::v1::test]
    fn keypad_click_and_clipboard() {
        let (mut cx, h) = fixture();
        // Geometry from the actual rendered layout, first centre in row 4.
        let x = MARGIN + DIAMETER / 2.;
        let y = HEIGHT - MARGIN - DIAMETER / 2. - (DIAMETER + GAP);
        click(&mut cx, h, x, y);
        assert_eq!(state(&mut cx, h).0, "1");
        key(&mut cx, h, "2");
        key(&mut cx, h, "*");
        key(&mut cx, h, "3");
        key(&mut cx, h, "ctrl-c");
        assert_eq!(
            cx.update(|cx| cx.read_from_clipboard().unwrap().text().unwrap()),
            "12×3"
        );
        key(&mut cx, h, "escape");
        cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("1,234.5+10% =".into())));
        key(&mut cx, h, "ctrl-v");
        assert_eq!(state(&mut cx, h).0, "1234.5+10%");
        key(&mut cx, h, "enter");
        assert_eq!(state(&mut cx, h).0, "1357.95");
        assert_eq!(state(&mut cx, h).1, 1);
    }
    #[::core::prelude::v1::test]
    fn history_scrolls_and_menu_clears() {
        let (mut cx, h) = fixture();
        for _ in 0..6 {
            for k in ["1", "+", "2", "enter"] {
                key(&mut cx, h, k);
            }
        }
        assert_eq!(state(&mut cx, h).1, 6);
        cx.update_window(h, |v, _, cx| {
            let e = v.downcast::<CalculatorView>().unwrap();
            let s = e.read(cx);
            assert!(s.scroll.max_offset().y > px(0.));
            assert_eq!(s.scroll.offset().y, -s.scroll.max_offset().y);
        })
        .unwrap();
        click(&mut cx, h, 252., 20.);
        cx.update_window(h, |v, _, cx| {
            assert!(v.downcast::<CalculatorView>().unwrap().read(cx).menu == Some(Menu::App));
        })
        .unwrap();
        // Tab and menu use the same real event dispatch as the keypad.
        click(&mut cx, h, 103., 53.);
        cx.update_window(h, |v, _, cx| {
            assert!(v.downcast::<CalculatorView>().unwrap().read(cx).menu == Some(Menu::Edit));
        })
        .unwrap();
        click(&mut cx, h, 104., 154.);
        assert_eq!(state(&mut cx, h).1, 0);
        assert_eq!(state(&mut cx, h).0, "3");
    }
}
