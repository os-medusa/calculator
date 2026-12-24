# Calculator – native Lawn integration preview

This topic branch follows the original Cutefish architecture. The earlier
standalone Rust port remains in `feature/gpui-port` and the stable C++ main
and official Bundle release pipeline are unchanged.

- Shared Lawn Toolkit Application, WindowSpec, WindowHeader, Menu,
  AppearanceWatcher and original Cutefish Wayland main-menu v1 protocol.
- A single menu model is attached to the active native xdg_toplevel;
  unsupported compositors get the same menu in the window.
- Calculator-specific arithmetic and keypad remain Rust application code.
- No changes to the Cutefish compositor or protocol definitions.

## Build

The Toolkit repository is private; clone access is required. The integration
does not vendor its code into the public Calculator repository. GPUI Fast
0.1.24 is pinned and the Linux backend carries one reviewed experimental
patch for lifetime-bound native extensions, sourced from
https://github.com/fakelog/gpui-fast/commit/36f171b05eac29a6ead24c2c81ea667fa5e9bf9d.
The Toolkit revision is pinned separately. Native extensions bind against
GPUI's initialized registry without a second synchronous Wayland roundtrip;
the main event queue retains ownership of the initial configure.

On Arch/Medusa, install Rust, the GPUI Linux development dependencies,
git/curl/patch, and the usual Mesa/Vulkan runtime. Then:

```sh
./scripts/prepare-native-deps.sh
cargo build --locked --release
cargo run --locked --release
```

The prepared dependencies are ignored by Git. No system installation or
privileged service is required. The script does not overwrite existing work.

## Test

```sh
cargo test --locked --features capture
cargo run --locked --features capture -- --capture /tmp/calculator-light.png
cargo run --locked --features capture -- --capture /tmp/calculator-dark.png --dark
```

Native smoke checks: focus Calculator then another app; check the top bar
menu follows focus; Copy/Paste, Clear History, enable/disable states, close
and reopen; verify no stale menus. The native protocol filter is optional
on non-Cutefish compositors and X11. No desktop or sandbox permissions are
broadened. The appearance service can be absent inside Bundle; standard
platform color scheme remains the fallback.

This private-dependency integration branch is not connected to the public
release workflow. See [port status](docs/port-status.md).

BSD-3-Clause; original author notices retained.
