set shell := ["bash", "-euo", "pipefail", "-c"]

# List the recipes
default:
    @just --list

# Every tree-wide lint
lint: uncomment ls-lint inline-tests types

# Refuse comments in code files
[positional-arguments]
uncomment *args:
    ./scripts/uncomment-lint.sh "$@"

# Check tracked file names against .ls-lint.yml
[positional-arguments]
ls-lint *args:
    ./scripts/ls-lint.sh "$@"

# Refuse tests outside tests/
inline-tests:
    ! git grep -nE '#!?\[(test\b|cfg(_attr)?\(.*\btest\b)' -- '*.rs' ':!tests/'

# Structs only in src/domain/models, enums only in src/domain/enums or src/domain/errors, one per file
types:
    ! git grep -nE '^\s*(pub(\([^)]*\))?\s+)?(struct|enum)\s' -- '*.rs' ':!src/domain/models/' ':!src/domain/enums/' ':!src/domain/errors/'
    ! git grep -nE '^\s*(pub(\([^)]*\))?\s+)?enum\s' -- src/domain/models/
    ! git grep -nE '^\s*(pub(\([^)]*\))?\s+)?struct\s' -- src/domain/enums/
    ! git grep -cE '^\s*(pub(\([^)]*\))?\s+)?(struct|enum)\s' -- src/domain/ | grep -v ':1$'
