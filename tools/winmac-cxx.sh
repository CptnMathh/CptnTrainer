#!/bin/sh
set -eu
mingw="${MINGW_PREFIX:-/opt/homebrew/opt/mingw-w64/toolchain-x86_64}"
headers=$(find "$mingw/x86_64-w64-mingw32/include/c++" -mindepth 1 -maxdepth 1 -type d | sort | tail -n 1)
test -n "$headers"
exec "${LLVM_PREFIX:-/opt/homebrew/opt/llvm}/bin/clang++" \
    --target=x86_64-w64-windows-gnu --sysroot="$mingw/x86_64-w64-mingw32" \
    -isystem "$headers" -isystem "$headers/x86_64-w64-mingw32" \
    -isystem "$headers/backward" "$@"
