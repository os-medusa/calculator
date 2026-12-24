#!/usr/bin/env bash
# SPDX-License-Identifier: BSD-3-Clause
# Cargo's crate/target names cannot contain dots; the distributable must
# match the Wayland app ID, desktop entry and Bundle manifest exactly.
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-"$PWD/target"}
cargo build --release --locked --target-dir "$target"
install -m755 "$target/release/lawn-calculator" "$target/release/ru.medusium.lawn.Calculator"
