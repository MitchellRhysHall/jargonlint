#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

crates=$(sed -n '/^\[dependencies\]/,/^\[/{s/^\([A-Za-z0-9_-]*\)\s*=.*/\1/p}' Cargo.toml | tr '-' '_' | paste -sd '|')
status=0
if [[ -n ${crates} ]]; then
    path="(^|[^:[:alnum:]_])(${crates})::"
    git grep -nE "${path}" -- 'src/*.rs' ':!src/infra/' ':!src/models/' && status=1
    git grep -nE "${path}" -- 'src/models/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
fi
std="(^|[^:[:alnum:]_])(std|core|alloc)::"
git grep -nE "${std}" -- 'src/*.rs' ':!src/infra/' ':!src/models/' && status=1
git grep -nE "${std}" -- 'src/models/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
if git grep -nwE 'String' -- '*.rs' ':!src/infra/' ':!src/models/structs/str.rs' ':!src/models/structs/str_buf.rs'; then
    echo "infra: String only inside the Str and StrBuf adapters; use Str or StrBuf" >&2
    status=1
fi
((status == 0)) || echo "infra: third-party crates go through src/infra/<crate>.rs, and so do std, core and alloc; src/models may only import either for derives and newtype fields" >&2
exit "${status}"
