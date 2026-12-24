# Rust port status

Source: `64108a808b11a234a04659680d50d75433e0e6fc`. The shipped executable, desktop entry and application ID are now
`ru.medusium.lawn.Calculator`. Translation strings and original author notices
are preserved; the former executable/desktop entry is not installed.

| Original | Rust | Notes |
|---|---|---|
| decimal.cpp / Natural | decimal.rs | BigUint replaces the bespoke unsigned limb engine; equivalent significant-digit half-even and fixed-decimal half-away rounding. Standalone decimal exponent input bounded to ±100000 (the calculator itself only permits magnitude 10^-1000 to <10^1000). |
| evaluator.cpp | evaluator.rs | Same grammar, order of operations, percentages, ans, byte error positions and overflow. Iterative unary signs avoid stack overflow. |
| calculator.cpp | calculator.rs | Key rules, full precision continuation, history, copy/paste filtering, C/AC and Unicode backspace. |
| main.cpp | main.rs | Lawn app ID and CLI; native GPUI Fast window. |
| calculatorwindow, keypad, historyview, expressionfield | view.rs | GPUI components, original SVG glyphs, two history rows, fixed 280×500 logical layout, scroll to end, keyboard and mouse. Long expressions use start ellipsis instead of clipping the leading edge exactly. |
| colors.cpp | view.rs | Original light/dark color values, default blue accent; GPUI platform appearance. System accent, Cutefish-specific theme signals and original gradient/shadow details are not yet equivalent. |
| Edit/Application/Window menus | view.rs | Local menu and About overlay, copy/paste, clear, minimize/hide and quit. Linux GPUI stores menus locally but does not export the Cutefish global menu. Hide currently maps to minimize. |
| KeyEvent physical keycode | GPUI Keystroke | GPUI 0.1.24 exposes key/key_char/modifiers, not the physical keycode. Same-symbol keys (e.g. both Enter keys) or layout changes while held cannot be tracked with original physical identity. Deactivation clears held keys. |
| Cutefish i18n | build.rs / i18n.rs | Existing PO data embedded without new strings. Startup locale selected from LC_ALL/LC_MESSAGES/LANG. Dynamic language changes not yet implemented. |
| CMake/install | Cargo + scripts/install-rust.sh | Staging includes desktop translations and license; no existing release workflow changed in repo-medusa. |

## Test mapping

Original Calculator and Evaluator assertions largely transferred directly;
declarative arithmetic and keypad cases retain the expected strings.
Decimal rounding, comparisons, parsing, magnitude and the long integer
range are checked. Original Natural limb-specific tests no longer apply
because storage is num-bigint. Real GPUI event dispatch covers key repeat,
click focus, clipboard and history. Headless screenshot commands exercise
the actual renderer, but do not substitute for native Wayland verification.

Next gate: launch on Medusa, check app ID, focus, blur, keyboard/numpad and
system theme with actual compositor. Global menu, desktop theme/accent, and
physical-key identities are concrete candidates for Lawn Toolkit integration
or a minimal upstream GPUI extension, not a prerequisite for this standalone
port. The private Lawn Toolkit is not copied into this public branch.

The branch CI stages and packages a test Bundle using the existing manifest
and the current Bundle main. It uploads a workflow artifact only, not a
release. Replacing the official repo-medusa/calculator workflow still needs
acceptance of the native Rust port. No changes to that repository or stable
C++ main were made.

Local differential verification: 1,506 deterministic expressions (including
long integers, tiny decimal operands, unary signs, arithmetic, percentages,
ans, and errors) were evaluated by the original C++ engine at the source commit
and the Rust engine; all formatted results and error kinds/byte positions
matched. This supplements the committed Rust regression tests.

## Shared architecture integration preview

This branch builds against the private Toolkit revision
`056d580ce5c6ee69d57bcb6e3628db309e064dad` and the Linux protocol extension
candidate `36f171b05eac29a6ead24c2c81ea667fa5e9bf9d`. Application/WindowSpec,
WindowHeader, theme, accent, fonts and menu model use Toolkit components,
not an independently drawn app titlebar. Maximize is visible but disabled,
as in original Calculator. One Menu tree with application and window roles
is reused by local fallback and native Cutefish Wayland v1.

The native hook owns resources until window teardown and drives its guest
queue from the existing Wayland connection; the genuine activation serial
is forwarded once for a matching focused window. No alternative D-Bus
global-menu mechanism and no compositor changes. The existing native
advertised protocol is required; unsupported platforms show a local menu.

The previous integrated preview passed 21 Calculator tests and the GPUI
Linux Wayland suite passed 63 tests (one environment-blocked DBus test).
A real Cutefish A/B trace showed that native menu discovery completed but
the first xdg_surface.configure was not dispatched; bypassing native menu
registration restored configure. The fix reuses GPUI's initialized registry
and binds without performing any second roundtrip. The updated Toolkit
wire regression verifies a single registry and sync, first configure,
will_open/ready/activated and teardown. Native panel focus, reopen, actual clipboard and packaged theme
received an initial positive native smoke confirmation on Cutefish; comprehensive interaction coverage is still separate. The old Bundle preview CI remains green
for f2568f6, not this integrated build. Do not broaden sandbox bus permissions
for appearance parity; if the private service is unavailable, use the
platform theme fallback. Private Toolkit source is not included here.
