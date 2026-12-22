#!/bin/bash
# CptnTrainer - Copyright (C) 2025-2026 CptnMath; see CptnTrainer-src/LICENSE.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
host="${WINMAC_ROOT:-$root/../WinMac}"
wine="${WINE:-$host/target/wine-cx/bin/wine}"
[[ -x "$wine" ]] || { echo "Set WINE or WINMAC_ROOT to an installed Wine runtime." >&2; exit 1; }
export WINEPREFIX="${CPTN_TEST_PREFIX:-$root/target/winmac-tests/prefix}"
export WINEDEBUG=-all
export WINEDLLOVERRIDES="mscoree,mshtml=;winedbg.exe=d${WINEDLLOVERRIDES:+;$WINEDLLOVERRIDES}"
mkdir -p "$WINEPREFIX"
exec "$wine" "$@"
