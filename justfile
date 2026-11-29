set shell := ["bash", "-euo", "pipefail", "-c"]

# List the recipes
default:
    @just --list

# Every tree-wide lint
lint: uncomment ls-lint inline-tests types infra shellcheck exemptions

# Refuse comments in code files
[positional-arguments]
uncomment *args:
    ./.github/workflows/lint/uncomment.sh "$@"

# Check tracked file names against .github/workflows/lint/ls-lint.yml
[positional-arguments]
ls-lint *args:
    ./.github/workflows/lint/ls-lint.sh "$@"

# Refuse tests outside tests/
inline-tests:
    ./.github/workflows/lint/inline-tests.sh

# Structs only in src/domain/models, enums only in src/domain/enums or src/domain/errors, one per file
types:
    ./.github/workflows/lint/types.sh

# Lint commit messages in a range, every commit by default
commits range="HEAD":
    ./.github/workflows/lint/commits.sh "{{range}}"

# Third-party crates and std only through src/infra
infra:
    ./.github/workflows/lint/infra.sh

# Lint shell scripts with every ShellCheck check on
shellcheck:
    ./.github/workflows/lint/shellcheck.sh

# Refuse inline lint exemptions and #[must_use]
exemptions:
    ./.github/workflows/lint/exemptions.sh
