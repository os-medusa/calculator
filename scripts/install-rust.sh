#!/usr/bin/env bash
# SPDX-License-Identifier: BSD-3-Clause
# Build as an ordinary user; DESTDIR can be an isolated package staging root.
set -euo pipefail
cd "$(dirname "$0")/.."
prefix=${PREFIX:-/usr/local}
dest=${DESTDIR:-}
target=${CARGO_TARGET_DIR:-"$PWD/target"}
CARGO_TARGET_DIR="$target" scripts/build-native.sh
bin="$target/release/ru.medusium.lawn.Calculator"
install -Dm755 "$bin" "$dest$prefix/bin/ru.medusium.lawn.Calculator"
desktop=$(mktemp)
trap 'rm -f "$desktop"' EXIT
"$bin" --print-desktop-entry > "$desktop"
install -Dm644 "$desktop" "$dest$prefix/share/applications/ru.medusium.lawn.Calculator.desktop"
install -Dm644 LICENSE "$dest$prefix/share/licenses/ru.medusium.lawn.Calculator/LICENSE"
