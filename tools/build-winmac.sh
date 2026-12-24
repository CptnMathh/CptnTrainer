#!/bin/bash
# CptnTrainer - Copyright (C) 2025-2026 CptnMath; see CptnTrainer-src/LICENSE.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
host="${WINMAC_ROOT:-$root/../WinMac}"
trainer="$root/CptnTrainer-src/Trainer src"
mode="${1:-build}"
case "$mode" in
    build|test|menu-test|smoke) ;;
    *) echo "Usage: $0 [build|test|menu-test|smoke] [test arguments]" >&2; exit 2 ;;
esac
[[ "$(uname -s)" == Darwin ]] || {
    echo "This helper cross-compiles on macOS. See docs/winmac.md for the Cargo feature." >&2
    exit 1
}
command -v brew >/dev/null || { echo "Homebrew is required for this helper." >&2; exit 1; }
export PATH="$(brew --prefix rustup)/bin:$PATH"
export RUSTUP_AUTO_INSTALL=0
[[ -x "$host/tools/macos/gnullvm-cc.sh" ]] || {
    echo "Set WINMAC_ROOT to a WinMac checkout with its macOS cross-compiler helper." >&2
    exit 1
}
if [[ -z "${RUSTUP_TOOLCHAIN:-}" ]]; then
    toolchain="$(cd "$host" && rustup show active-toolchain)"
    export RUSTUP_TOOLCHAIN="${toolchain%% *}"
fi
rustup target list --installed | grep -Fxq x86_64-pc-windows-gnullvm || {
    echo "Select an installed RUSTUP_TOOLCHAIN with x86_64-pc-windows-gnullvm, or run rustup target add x86_64-pc-windows-gnullvm." >&2
    exit 1
}
export MINGW_PREFIX="${MINGW_PREFIX:-$(brew --prefix mingw-w64)/toolchain-x86_64}"
export LLVM_PREFIX="${LLVM_PREFIX:-$(brew --prefix llvm)}"
export LLD_PREFIX="${LLD_PREFIX:-$(brew --prefix lld)}"
for asset in src/previews.bin src/data/peds.txt src/npc_display.inc \
             data/card.txt data/wand.txt data/uniquevehicle.txt data/easyvicecityshop.txt data/eastereggs.txt; do
    [[ -f "$trainer/CptnTrainer-menu/$asset" ]] || {
        echo "Missing build asset: $asset. Run: ruby tools/recover-winmac-assets.rb" >&2
        exit 1
    }
done
gcc_lib="$(find "$MINGW_PREFIX/lib/gcc/x86_64-w64-mingw32" -mindepth 1 -maxdepth 1 -type d | sort | tail -n 1)"
[[ -n "$gcc_lib" ]] || { echo "The MinGW runtime libraries are missing." >&2; exit 1; }
export CC_x86_64_pc_windows_gnullvm="$host/tools/macos/gnullvm-cc.sh"
export CXX_x86_64_pc_windows_gnullvm="$root/tools/winmac-cxx.sh"
export AR_x86_64_pc_windows_gnullvm="$LLVM_PREFIX/bin/llvm-ar"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER="$CC_x86_64_pc_windows_gnullvm"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUNNER="$root/tools/winmac-wine.sh"
export CARGO_TARGET_DIR="$root/target/winmac"
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-L native=$MINGW_PREFIX/x86_64-w64-mingw32/lib -L native=$gcc_lib -C link-arg=-static -C target-feature=+crt-static"
args=(--release --locked --manifest-path "$trainer/Cargo.toml" --target x86_64-pc-windows-gnullvm)
case "$mode" in
    build) cargo build "${args[@]}" --features winmac-native --lib ;;
    test)
        cargo test "${args[@]}" --features winmac-native --lib -- --test-threads=1 "${@:2}"
        exit ;;
    menu-test)
        cargo test "${args[@]}" -p CptnTrainer-menu --features winmac-native --lib -- --test-threads=1 "${@:2}"
        exit ;;
    smoke)
        cargo build "${args[@]}" --features winmac-native --lib --bin winmac-smoke ;;
esac
cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnullvm/release/CptnTrainer.dll" "$CARGO_TARGET_DIR/CptnTrainer.asi"
echo "Built: $CARGO_TARGET_DIR/CptnTrainer.asi (not installed)"
if [[ "$mode" == smoke ]]; then
    scratch="$(mktemp -d "${TMPDIR:-/tmp}/cptn-winmac-smoke.XXXXXX")"
    trap 'rm -rf "$scratch"' EXIT
    winpath() { printf 'Z:%s' "$1" | tr '/' '\\'; }
    "$root/tools/winmac-wine.sh" "$CARGO_TARGET_DIR/x86_64-pc-windows-gnullvm/release/winmac-smoke.exe" \
        "$(winpath "$CARGO_TARGET_DIR/CptnTrainer.asi")" \
        "$(winpath "$CARGO_TARGET_DIR/menu-frame.bin")" "$(winpath "$scratch")"
fi
