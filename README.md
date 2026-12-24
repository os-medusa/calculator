# Calculator (Rust / GPUI Fast)

The first standalone Lawn application for Medusa OS, ported from the
[Cutefish Calculator at 64108a8](https://github.com/os-medusa/calculator/tree/64108a808b11a234a04659680d50d75433e0e6fc).
The stable C++ implementation remains on `main` while this branch is tested.

- Native Wayland (and X11 fallback), GPUI Fast 0.1.24.
- Exact decimal arithmetic, 160 significant-digit precision, 1000-digit
  integer range, percentage semantics and history.
- Circular keypad with original SVG symbols, keyboard and clipboard.
- Light/dark platform appearance and compositor-backed window blur.
- 23 existing translation catalogs embedded; same executable and desktop ID.

## Build on Arch / Medusa

```sh
sudo pacman -S --needed rust base-devel pkgconf wayland libxkbcommon libxkbcommon-x11 libxcb libx11 fontconfig freetype2 mesa vulkan-icd-loader
cargo build --locked --release
cargo run --locked --release
```

Install to a staging directory (no root required):

```sh
DESTDIR="$PWD/payload" PREFIX=/usr ./scripts/install-rust.sh
./payload/usr/bin/cutefish-calculator
```

The old Bundle release repository is not changed by this branch. Native
staging retains the executable, desktop entry and BSD license. The branch CI
packages and verifies a test Calculator.bundle using Bundle main, without
publishing a release; see [port status](docs/port-status.md).

## Verify

```sh
cargo test --locked --no-default-features
cargo test --locked --features capture
cargo run --locked --features capture -- --capture /tmp/calculator-light.png
cargo run --locked --features capture -- --capture /tmp/calculator-dark.png --dark
```

Capture uses actual GPUI rendering with a headless WGPU renderer, not a
mockup. No custom compositor, native renderer fork or framework modifications.

## License

BSD-3-Clause; see [LICENSE](LICENSE). Original Reion Wong notices retained.
