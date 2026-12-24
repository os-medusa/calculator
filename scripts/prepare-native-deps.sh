#!/usr/bin/env bash
# SPDX-License-Identifier: BSD-3-Clause
# This experimental branch keeps the private Toolkit out of the public source tree.
# The GPUI patch is against exactly the crates.io package, not an unpinned fork.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p deps
toolkit_commit=2884fc1f27cf94749cc90ff13c19ac94834a84d1
if [[ ! -e deps/lawn-toolkit ]]; then
    git clone --no-checkout https://github.com/os-medusa/lawn-toolkit.git deps/lawn-toolkit
    git -C deps/lawn-toolkit checkout --detach "$toolkit_commit"
fi
[[ "$(git -C deps/lawn-toolkit rev-parse HEAD)" == "$toolkit_commit" ]] || {
    echo "deps/lawn-toolkit must be at $toolkit_commit; existing checkout not changed" >&2
    exit 1
}
crate_sha=6cc51a31e5e6ced7a24010af692016d99c3748c5aaa00873e6f9179dd94e24ec
patch_file="$PWD/patches/gpui-fast-linux-0.1.24-native-menu.patch"
patch_sha=$(sha256sum "$patch_file" | cut -d' ' -f1)
if [[ ! -e deps/gpui-fast-linux ]]; then
    tmp=$(mktemp -d "$PWD/deps/.native-menu.XXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    # Prefer the verified crate cache for offline builds.
    shopt -s nullglob
    cached=( "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/gpui-fast-linux-0.1.24.crate )
    if (( ${#cached[@]} )); then
        cp "${cached[0]}" "$tmp/crate.tar.gz"
    else
        curl -fsSL https://static.crates.io/crates/gpui-fast-linux/gpui-fast-linux-0.1.24.crate -o "$tmp/crate.tar.gz"
    fi
    printf '%s  %s\n' "$crate_sha" "$tmp/crate.tar.gz" | sha256sum -c -
    tar -xzf "$tmp/crate.tar.gz" -C "$tmp"
    patch --batch --forward -p1 -d "$tmp/gpui-fast-linux-0.1.24" < "$patch_file"
    printf '%s\n' "$patch_sha" > "$tmp/gpui-fast-linux-0.1.24/.medusa-patch-sha256"
    mv "$tmp/gpui-fast-linux-0.1.24" deps/gpui-fast-linux
elif [[ ! -f deps/gpui-fast-linux/.medusa-patch-sha256 ]] || [[ "$(cat deps/gpui-fast-linux/.medusa-patch-sha256)" != "$patch_sha" ]]; then
    echo "Existing deps/gpui-fast-linux was not prepared with this exact patch; not overwritten" >&2
    exit 1
fi
