#!/usr/bin/env bash
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2

crates=$(sed -n '/^\[dependencies\]/,/^\[/{s/^\([A-Za-z0-9_-]*\)\s*=.*/\1/p}' Cargo.toml | tr '-' '_' | paste -sd '|')
[[ -n ${crates} ]] || exit 0
path="(^|[^:[:alnum:]_])(${crates})::"
status=0
git grep -nE "${path}" -- 'src/*.rs' ':!src/infra/' ':!src/domain/' && status=1
git grep -nE "${path}" -- 'src/domain/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
((status == 0)) || echo "infra: third-party crates go through src/infra/<crate>.rs; src/domain may only import them for derives and newtype fields" >&2
exit "${status}"
