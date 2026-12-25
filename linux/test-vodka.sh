#!/usr/bin/env bash
# Integration test with the official v3.3.0 installer. No Windows code runs.
set -euo pipefail
script=$(dirname -- "$0")/vodka.sh
asset=${1:?Pass the official v3.3.0 installer}
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_DATA_HOME="$tmp/user data"
unset LARP_NO_MODS
root=$XDG_DATA_HOME/cptntrainer/vodka
dll=$root/mods/CptnTrainer.dll
reject() {
    if bash "$script" "$@" >/dev/null 2>&1; then
        echo "Unexpected success: $*" >&2
        exit 1
    fi
}
mkdir -p "$tmp/fake vodka/linux"
cat > "$tmp/fake vodka/linux/run.sh" <<'RUNNER'
set -eu
root=$XDG_DATA_HOME/cptntrainer/vodka
[[ $LARP_MODS_DIR == "$root/mods" && $LARP_LINUX_DATA == "$root/data" ]]
[[ $LARP_LOG_FILE == "$root/vodka.log" ]]
[[ $# == 4 && $1 == "game folder" && $2 == -- && $3 == --console && $4 == series-s ]]
touch "$root/ran"
RUNNER
args=(run "$tmp/fake vodka" "game folder" -- --console series-s)
reject "${args[@]}"
echo invalid > "$tmp/bad.exe"
reject install "$tmp/bad.exe"
[[ ! -e $dll ]]
bash "$script" install "$asset"
bash "$script" install "$asset"
LARP_NO_MODS=1 reject "${args[@]}"
[[ ! -e $root/ran ]]
bash "$script" "${args[@]}"
[[ -f $root/ran ]]
echo changed > "$dll"
reject "${args[@]}"
reject install "$asset"
[[ $(cat "$dll") == changed ]]
echo 'Passed'
