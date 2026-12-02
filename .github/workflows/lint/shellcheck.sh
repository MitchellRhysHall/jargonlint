#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Runs ShellCheck over each tracked shell script with the settings in
.shellcheckrc: all checks are on, and hits at each level fail.

Run it: just shellcheck

Shell scripts are tracked *.sh files, and tracked files that start with #!
and sh or bash.

Runs ShellCheck 0.11.0 (github.com/koalaman/shellcheck): the copy on PATH if it
is that version, else the release file, which it can fetch once into
${XDG_CACHE_HOME:-~/.cache}/shellcheck-0.11.0 and check with its sha256.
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
    echo "shellcheck-lint: unknown flag: $1" >&2
    exit 2
    ;;
esac

VERSION=0.11.0
source "${PWD}/.github/workflows/lint/lib-fetch.sh"

find_shellcheck() {
  local found=""
  command -v shellcheck >/dev/null && found="$(shellcheck --version 2>/dev/null)"
  if [[ "${found}" == *$'\nversion: '"${VERSION}"$'\n'* ]]; then
    command -v shellcheck
    return
  fi
  local target sum os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}-${arch}" in
    Linux-x86_64) target=linux.x86_64 sum=b7af85e41cc99489dcc21d66c6d5f3685138f06d34651e6d34b42ec6d54fe6f6 ;;
    Linux-aarch64) target=linux.aarch64 sum=68a8133197a50beb8803f8d42f9908d1af1c5540d4bb05fdfca8c1fa47decefc ;;
    Darwin-x86_64) target=darwin.x86_64 sum=c2c15e08df0e8fbc374c335b230a7ee958c313fa5714817a59aa59f1aa594f51 ;;
    Darwin-arm64) target=darwin.aarch64 sum=339b930feb1ea764467013cc1f72d09cd6b869ebf1013296ba9055ab2ffbd26f ;;
    *)
      echo "shellcheck-lint: no ShellCheck ${VERSION} release for ${os} ${arch}" >&2
      return 2
      ;;
  esac
  fetch_pinned shellcheck "${VERSION}" "https://github.com/koalaman/shellcheck/releases/download/v${VERSION}/shellcheck-v${VERSION}.${target}.tar.gz" "${sum}" "shellcheck-v${VERSION}/shellcheck"
}

FILE_LIST="$(mktemp)" || exit 2
git ls-files -z -- ':!tests/fixtures/' >"${FILE_LIST}" || exit 2
mapfile -d '' TRACKED <"${FILE_LIST}"
rm -f "${FILE_LIST}"
FILES=()
for f in "${TRACKED[@]}"; do
  [[ -f "${f}" ]] || continue
  if [[ "${f}" == *.sh ]]; then
    FILES+=("${f}")
    continue
  fi
  IFS= read -r first <"${f}" || continue
  [[ "${first}" =~ ^#!.*[/[:space:]](ba)?sh([[:space:]]|$) ]] && FILES+=("${f}")
done
((${#FILES[@]})) || exit 0

SHELLCHECK="$(find_shellcheck)" || exit 2
"${SHELLCHECK}" -- "${FILES[@]}" && exit 0

echo "shellcheck-lint: fix the hits above; see https://www.shellcheck.net/wiki/SC<code>." >&2
exit 1
