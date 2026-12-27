#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"

./build.sh
sync_bin=$HOME/.local/bin/sunbird-omarchy-sync
sunbird=$(target/release/sunbird-omarchy-sync --sunbird-home)
plugin=$sunbird/plugins/omarchy-themes.wasm
hook=$HOME/.config/omarchy/hooks/theme-set.d/sunbird-omarchy

check_destination() {
  if [[ -L $2 ]] || { [[ -e $2 ]] && ! cmp -s -- "$1" "$2"; }; then
    echo "Back up and move the conflicting file before installing: $2" >&2
    exit 1
  fi
}

check_destination target/omarchy-themes.wasm "$plugin"
check_destination target/release/sunbird-omarchy-sync "$sync_bin"
check_destination sunbird-omarchy "$hook"
if [[ -e $sunbird/plugins/omarchy-themes.js ]]; then
  echo "A JavaScript plugin already uses the name omarchy-themes." >&2
  exit 1
fi

target/release/sunbird-omarchy-sync
install -Dm755 target/release/sunbird-omarchy-sync "$sync_bin"
omarchy hook install theme-set "$PWD/sunbird-omarchy"
install -Dm600 target/omarchy-themes.wasm "$plugin"
echo "Installed $plugin"
echo "Relaunch Discord Phoenix once to load the plugin."
