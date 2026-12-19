#!/usr/bin/env bash
# CptnTrainer by CptnMath (C) 2025-2026. AGPLv3 with additional terms.
# See CptnTrainer-src/LICENSE. Keep this attribution.
set -euo pipefail
umask 077

die() { printf 'CptnTrainer: %s\n' "$*" >&2; exit 1; }
usage() {
    echo 'Usage: bash linux/vodka.sh install /path/to/CptnTrainer-Injector.exe'
    echo '       bash linux/vodka.sh run /path/to/vodka [--print-env] GAME [-- OPTIONS...]'
}

base=${XDG_DATA_HOME:-}
[[ $base == /* ]] || base=$HOME/.local/share
root=$base/cptntrainer/vodka
mods=$root/mods
dll=$mods/CptnTrainer.dll

# Only this exact official v3.3.0 asset has the layout below. The matching
# DLL is embedded verbatim by include_bytes! in the Windows release build.
exe_hash=8ba6b5647d6b7fc402d26198bfcbd2c4b3d473193a474da194bcb01714cb7b09
dll_hash=78b0a5b3d4146e4b92596153e00e5df6cf2252f98e6048a18681c281fb6ccb86
matches() {
    local sum
    sum=$(sha256sum < "$1") || return 1
    [[ ${sum%% *} == "$2" ]]
}

case ${1:-} in
    install)
        [[ $# == 2 && -f $2 ]] || die 'Pass the v3.3.0 installer file.'
        matches "$2" "$exe_hash" || die 'Expected the official Release-v3.3.0 installer. Check the version and download.'
        mkdir -p -- "$mods"
        if [[ -e $dll || -L $dll ]]; then
            [[ -f $dll && ! -L $dll ]] && matches "$dll" "$dll_hash" || die "Refusing to replace $dll"
            echo 'Already installed.'
            exit 0
        fi
        tmp=$(mktemp "$mods/.trainer.XXXXXXXX")
        trap 'rm -f -- "$tmp"' EXIT
        dd if="$2" of="$tmp" bs=1M iflag=skip_bytes,count_bytes skip=366696 count=42474496 status=none
        matches "$tmp" "$dll_hash" || die 'Embedded DLL checksum mismatch.'
        ln -T -- "$tmp" "$dll"
        echo "Installed $dll"
        ;;
    run)
        [[ $# -ge 3 ]] || { usage >&2; exit 2; }
        runner=$2/linux/run.sh
        shift 2
        [[ -f $runner ]] || die "Cannot find $runner"
        [[ -f $dll && ! -L $dll ]] && matches "$dll" "$dll_hash" || die 'Missing or changed DLL. Check the installation.'
        [[ ${LARP_NO_MODS:-0} != 1 ]] || die 'LARP_NO_MODS=1 disables the trainer.'
        export LARP_MODS_DIR="$mods"
        export LARP_LINUX_DATA="$root/data"
        export LARP_LOG_FILE="$root/vodka.log"
        printf 'Extra mods: %s\nGame data: %s\n' "$LARP_MODS_DIR" "$LARP_LINUX_DATA"
        exec bash -- "$runner" "$@"
        ;;
    -h|--help) usage ;;
    *) usage >&2; exit 2 ;;
esac
