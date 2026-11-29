#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

decl='^\s*(pub(\([^)]*\))?\s+)?'
status=0
git grep -nE "${decl}(struct|enum)\s" -- '*.rs' ':!src/domain/models/' ':!src/domain/enums/' ':!src/domain/errors/' && status=1
git grep -nE "${decl}enum\s" -- src/domain/models/ && status=1
git grep -nE "${decl}struct\s" -- src/domain/enums/ && status=1
git grep -cE "${decl}(struct|enum)\s" -- src/domain/ | grep -v ':1$' && status=1
((status == 0)) || echo "types: structs go in src/domain/models, enums in src/domain/enums or src/domain/errors, one per file" >&2
exit "${status}"
