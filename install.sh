#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
id=seb.tracr-workspaces
old=seb.tracr-pips
plugins="$HOME/.config/omarchy/plugins"
if [[ ${1:-} == --rollback ]]; then
  omarchy plugin disable "$id"
  if [[ -d $plugins/$old ]]; then
    omarchy bar put "$old" --after omarchy.workspaces
  fi
  exit 0
fi
if [[ ! -d $plugins/$id ]]; then
  omarchy plugin add "$PWD" --yes
fi
omarchy plugin validate "$plugins/$id"
if jq -e --arg old "$old" 'any(.bar.layout[][]; .id == $old)' "$HOME/.config/omarchy/shell.json" >/dev/null; then
  omarchy plugin disable "$old"
  trap 'omarchy bar put "$old" --after omarchy.workspaces' ERR
fi
omarchy plugin enable "$id"
