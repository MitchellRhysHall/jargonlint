#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Refuses every inline lint exemption and every #[must_use]. In Rust code that
is an #[expect(..)], an #[allow(..)], a #[warn(..)], their #![..] crate forms,
a cfg_attr that wraps one, and #[must_use] in any form. In shell scripts,
the justfile and workflow files it is a ShellCheck disable directive or a
source directive pointed at /dev/null. A site that trips a lint gets an
implementation that does not. A rule that cannot work in this codebase is
turned off in Cargo.toml [lints] or .shellcheckrc. Test code is held to the
same rules. There is no allow list.

Usage: just exemptions
EOF2
}
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

case "${1:-}" in
  -h | --help)
    help_text
    exit 0
    ;;
  "") ;;
  *)
    echo "exemption-lint: unknown argument: $1" >&2
    exit 2
    ;;
esac

attribute='#!?\[(cfg_attr\(.*)?(expect|allow|warn)\(|#!?\[(cfg_attr\(.*)?must_use'
directive='(^|[[:space:]])# *shellcheck +(.* )?(disable=|source=/dev/null)'

FILE_LIST="$(mktemp)" || exit 2
git ls-files -z >"${FILE_LIST}" || exit 2
mapfile -d '' TRACKED <"${FILE_LIST}"
rm -f "${FILE_LIST}"
shell=()
for f in "${TRACKED[@]}"; do
  [[ -f "${f}" ]] || continue
  first=""
  IFS= read -r first <"${f}"
  if [[ "${f}" == *.sh || "${first}" =~ ^#!.*[/[:space:]](ba)?sh([[:space:]]|$) ]]; then
    shell+=("${f}")
  fi
done

status=0
git grep -nIE "${attribute}" -- '*.rs' && status=1
git grep -nIE "${directive}" -- "${shell[@]}" justfile '.github/workflows/*' && status=1
((status == 0)) || echo "exemption-lint: fix the code above, or turn the rule off in Cargo.toml [lints] or .shellcheckrc" >&2
exit "${status}"
