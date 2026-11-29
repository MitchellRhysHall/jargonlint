#!/usr/bin/env bash

help_text() {
  cat <<'EOF'
Refuses a comment in a code file, doc comments (///, //!, /** */)
included: the why behind a line goes in the commit message or the README.
Kept: SAFETY: reasons on unsafe blocks and the ShellCheck hints listed in
.github/workflows/lint/uncomment.toml. uncomment's own keep-list is off: it matches words such as
"debug" and "preview" anywhere in a comment.

Usage: just uncomment [--staged|--fix]
  (no args)  every tracked code file
  --staged   the staged code files, as staged
  --fix      remove the comments the check would refuse, in place

Code files are *.rs, *.sh and *.toml.

Runs uncomment 3.10.4 (github.com/Goldziher/uncomment): the copy on PATH if it
is that version, else a release tarball fetched once into
${XDG_CACHE_HOME:-~/.cache}/uncomment-3.10.4 and checked against its sha256.
EOF
}
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

MODE=check
case "${1:-}" in
  --staged) MODE=staged ;;
  --fix) MODE=fix ;;
  -h | --help)
    help_text
    exit 0
    ;;
  "") ;;
  *)
    echo "uncomment-lint: unknown argument: $1" >&2
    exit 2
    ;;
esac

VERSION=3.10.4
SCOPE=('*.rs' '*.sh' '*.toml')

source "${PWD}/.github/workflows/lint/lib-fetch.sh"

find_uncomment() {
  local found=""
  command -v uncomment >/dev/null && found="$(uncomment --version 2>/dev/null)"
  if [[ "${found}" == "uncomment ${VERSION}" ]]; then
    command -v uncomment
    return
  fi
  local target sum os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}-${arch}" in
    Linux-x86_64) target=x86_64-unknown-linux-gnu sum=206d97279c55b9c0dbc33f5a0bf5a8dfc00a4d828ec4c7e3988e4c7d509cf27d ;;
    Linux-aarch64) target=aarch64-unknown-linux-gnu sum=0b05019a9a1eab1088c78c31e6133059d3c2bab6c0ed60ce7034047ba8e459fb ;;
    Darwin-x86_64) target=x86_64-apple-darwin sum=651dccb592a0a739c37ef03fa8ab3cf792167a2f4a323b969d6bcc1264df2d05 ;;
    Darwin-arm64) target=aarch64-apple-darwin sum=b1a530dab7ab28ce359948d7770534d56ac3b0bc39319bc9f9eb4f4931793a75 ;;
    *)
      echo "uncomment-lint: no uncomment ${VERSION} release for ${os} ${arch}" >&2
      return 2
      ;;
  esac
  fetch_pinned uncomment "${VERSION}" "https://github.com/Goldziher/uncomment/releases/download/v${VERSION}/uncomment-${target}.tar.gz" "${sum}"
}

FILE_LIST="$(mktemp)" || exit 2
if [[ "${MODE}" == staged ]]; then
  git diff --cached --name-only --diff-filter=ACMR -z -- "${SCOPE[@]}" >"${FILE_LIST}"
else
  git ls-files -z -- "${SCOPE[@]}" >"${FILE_LIST}"
fi || exit 2
mapfile -d '' FILES <"${FILE_LIST}"
rm -f "${FILE_LIST}"
((${#FILES[@]})) || exit 0

UNCOMMENT="$(find_uncomment)" || exit 2
CONFIG="${PWD}/.github/workflows/lint/uncomment.toml"

if [[ "${MODE}" == staged ]]; then
  STAGE="$(mktemp -d)" || exit 2
  trap 'rm -rf "$STAGE"' EXIT
  printf '%s\0' "${FILES[@]}" | git checkout-index -z --stdin --prefix="${STAGE}/" || exit 2
  cd "${STAGE}" || exit 2
fi

if [[ "${MODE}" == fix ]]; then
  "${UNCOMMENT}" --config "${CONFIG}" --quiet --threads 0 -- "${FILES[@]}"
  exit
fi

"${UNCOMMENT}" --config "${CONFIG}" --check --threads 0 -- "${FILES[@]}"
case $? in
  0) exit 0 ;;
  1) ;;
  *)
    echo "uncomment-lint: uncomment could not finish the check" >&2
    exit 2
    ;;
esac

echo "uncomment-lint: move the why into the commit message or the docs; .github/workflows/lint/uncomment.sh --fix drops the rest." >&2
exit 1
