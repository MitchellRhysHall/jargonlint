#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

status=0
for manifest in . plugin/.claude-plugin/plugin.json; do
  claude plugin validate --strict "${manifest}" || status=1
done
exit "${status}"
