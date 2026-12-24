#!/usr/bin/env bash
# SPDX-License-Identifier: BSD-3-Clause
# Build as an ordinary user; DESTDIR can be an isolated package staging root.
set -euo pipefail
cd "$(dirname "$0")/.."
prefix=${PREFIX:-/usr/local}
dest=${DESTDIR:-}
target=${CARGO_TARGET_DIR:-"$PWD/target"}
cargo build --release --locked --target-dir "$target"
bin="$target/release/cutefish-calculator"
install -Dm755 "$bin" "$dest$prefix/bin/cutefish-calculator"
desktop=$(mktemp)
trap 'rm -f "$desktop"' EXIT
"$bin" --print-desktop-entry > "$desktop"
install -Dm644 "$desktop" "$dest$prefix/share/applications/cutefish-calculator.desktop"
install -Dm644 LICENSE "$dest$prefix/share/licenses/cutefish-calculator/LICENSE"
