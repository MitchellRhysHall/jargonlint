#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

if git grep -nE '#!?\[(test\b|cfg(_attr)?\(.*\btest\b)' -- '*.rs' ':!tests/'; then
  echo "inline-tests: move the tests above into tests/" >&2
  exit 1
fi
