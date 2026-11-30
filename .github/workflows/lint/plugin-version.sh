#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

want="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[[ -n "${want}" ]] || { echo "plugin-version: no version in Cargo.toml" >&2; exit 2; }
status=0
for check in 'plugin/plugin.json:.version' '.claude-plugin/marketplace.json:.plugins[0].version'; do
  file="${check%%:*}"
  got="$(jq -r "${check#*:}" "${file}")" || exit 2
  [[ "${got}" == "${want}" ]] || { echo "plugin-version: ${file} has ${got}, Cargo.toml has ${want}" >&2; status=1; }
done
cmp -s plugin/plugin.json plugin/.claude-plugin/plugin.json || { echo "plugin-version: plugin/.claude-plugin/plugin.json differs from plugin/plugin.json" >&2; status=1; }
cmp -s LICENSE plugin/LICENSE || { echo "plugin-version: plugin/LICENSE differs from LICENSE" >&2; status=1; }
exit "${status}"
