#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

declare -A allowed=(
    [domain]='domain|models'
    [infra]='infra|models'
    [models]='models|infra'
    [repos]='repos|infra|models'
    [services]='services|infra|domain|models|repos'
    [controllers]='controllers|infra|services|models'
)
status=0
git grep -nE 'crate::(\{|[A-Z])|super::super::' -- 'src/*.rs' ':!src/lib.rs' ':!src/main.rs' && status=1
for layer in "${!allowed[@]}"; do
    git grep -noE 'crate::[a-z_]+' -- "src/${layer}/" | grep -vE ":crate::(${allowed[${layer}]})$" && status=1
done
((status == 0)) || echo "layers: name the module in each crate path; domain and infra use models; models use infra types; repos use infra and models; services use infra, domain, models and repos; controllers use infra, services and models" >&2
exit "${status}"
