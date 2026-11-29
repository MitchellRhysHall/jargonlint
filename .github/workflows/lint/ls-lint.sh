#!/usr/bin/env bash

help_text() {
  cat <<'EOF'
Refuses a file or directory name that breaks the naming rules in
.github/workflows/lint/ls-lint.yml: kebab-case by default, snake_case for Rust,
SCREAMING_SNAKE_CASE for Markdown.

Usage: just ls-lint [--staged]
  (no args)  every tracked path
  --staged   the paths a commit adds or renames

Only tracked names are checked: they are copied as empty files into a temp
tree and ls-lint walks that tree, so build output, caches and other untracked
files never count. ls-lint given paths as arguments checks only the files, not
the directories they sit in; the temp tree has both.

Runs ls-lint 2.3.2 (github.com/loeffel-io/ls-lint): the copy on PATH if it is
that version, else a release binary fetched once into
${XDG_CACHE_HOME:-~/.cache}/ls-lint-2.3.2 and checked against its sha256.
EOF
}
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

MODE=check
case "${1:-}" in
  --staged) MODE=staged ;;
  -h | --help)
    help_text
    exit 0
    ;;
  "") ;;
  *)
    echo "ls-lint: unknown argument: $1" >&2
    exit 2
    ;;
esac

VERSION=2.3.2
source "${PWD}/.github/workflows/lint/lib-fetch.sh"

find_ls_lint() {
  local found=""
  command -v ls-lint >/dev/null && found="$(ls-lint -version 2>/dev/null)"
  if [[ "${found%%$'\n'*}" == "ls-lint v${VERSION}" ]]; then
    command -v ls-lint
    return
  fi
  local target sum os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}-${arch}" in
    Linux-x86_64) target=linux-amd64 sum=571e382a0908fd22393869fd0dff575e6f17a6130211930fc43b37a1e0630068 ;;
    Linux-aarch64) target=linux-arm64 sum=b8466eb60200b3bc4d92a3f0710c9adcdc8b9fff5941347b6a2f4ae837ca2015 ;;
    Darwin-x86_64) target=darwin-amd64 sum=170ba593d732c015942b415101258cdcabf236ab2e569d498e1855823b8247ba ;;
    Darwin-arm64) target=darwin-arm64 sum=8ab48bd06886bb0b293d166f3f6cde17f3a5e07b6039bbb935c4e50a07cec727 ;;
    *)
      echo "ls-lint: no ls-lint ${VERSION} release for ${os} ${arch}" >&2
      return 2
      ;;
  esac
  fetch_pinned ls-lint "${VERSION}" "https://github.com/loeffel-io/ls-lint/releases/download/v${VERSION}/ls-lint-${target}" "${sum}"
}

FILE_LIST="$(mktemp)" || exit 2
if [[ "${MODE}" == staged ]]; then
  git diff --cached --name-only --diff-filter=AR -z >"${FILE_LIST}"
else
  git ls-files -z >"${FILE_LIST}"
fi || exit 2
mapfile -d '' FILES <"${FILE_LIST}"
rm -f "${FILE_LIST}"
((${#FILES[@]})) || exit 0

LS_LINT="$(find_ls_lint)" || exit 2

TREE="$(mktemp -d)" || exit 2
trap 'rm -rf "$TREE"' EXIT
DIRS=("${TREE}")
for f in "${FILES[@]}"; do [[ "${f}" == */* ]] && DIRS+=("${TREE}/${f%/*}"); done
mkdir -p -- "${DIRS[@]}" || exit 2
for f in "${FILES[@]}"; do : >"${TREE}/${f}" || exit 2; done

"${LS_LINT}" -config "${PWD}/.github/workflows/lint/ls-lint.yml" -workdir "${TREE}" && exit 0

echo "ls-lint: rename the paths above (git mv) to match .ls-lint.yml." >&2
exit 1
