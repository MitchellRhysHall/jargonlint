#!/usr/bin/env bash
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2

crates=$(sed -n '/^\[dependencies\]/,/^\[/{s/^\([A-Za-z0-9_-]*\)\s*=.*/\1/p}' Cargo.toml | tr '-' '_' | paste -sd '|')
status=0
if [[ -n ${crates} ]]; then
    path="(^|[^:[:alnum:]_])(${crates})::"
    git grep -nE "${path}" -- 'src/*.rs' ':!src/infra/' ':!src/domain/' && status=1
    git grep -nE "${path}" -- 'src/domain/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
fi
std="(^|[^:[:alnum:]_])(std|core|alloc)::"
git grep -nE "${std}" -- 'src/*.rs' ':!src/infra/' ':!src/domain/' ':!src/repos/' && status=1
git grep -nE "${std}" -- 'src/domain/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
((status == 0)) || echo "infra: third-party crates go through src/infra/<crate>.rs; std, core and alloc also go through src/repos; src/domain may only import either for derives and newtype fields" >&2
exit "${status}"
