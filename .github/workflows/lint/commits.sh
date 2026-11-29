#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2

range="${1:-HEAD}"
shas="$(git rev-list --no-merges "${range}")" || {
  echo "commits: cannot resolve '${range}'" >&2
  exit 2
}

status=0
msg="$(mktemp)" || exit 2
trap 'rm -f "$msg"' EXIT
while read -r sha; do
  [[ -n "${sha}" ]] || continue
  git log -1 --format=%B "${sha}" >"${msg}"
  "${top}/.githooks/commit-msg" "${msg}" || {
    subject="$(git log -1 --format=%s "${sha}")" || subject=""
    echo "commits: ${sha} ${subject}" >&2
    status=1
  }
done <<<"${shas}"
exit "${status}"
