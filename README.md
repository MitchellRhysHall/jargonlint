# jargonlint

An extremely fast linter for words and reading level in code and docs.

Language models love jargon. They fill code and docs with words few people
know and sentences few people can read. jargonlint holds them to a fixed set
of English words and a target reading grade, and fails the build when they
stray.

It lints this repo, 124 files, in 7 ms.

## How it works

You list the words you allow in `jargonlint.toml`. Any other word of four or
more letters is a finding. Five formulas give each sentence of prose a grade,
and a sentence fails when three of them put it over grade 9.

A grade is the US school grade at which people can read the sentence.
Sentences with fewer than five words are skipped. Grades stay off until
`readability.files` names the files to check, and this repo grades its
Markdown.

## Usage

```sh
jargonlint [OPTIONS] [PATH...]
jargonlint --stdin [--stdin-filename PATH] < file.md
```

| Option | Use |
| --- | --- |
| `-c, --config PATH` | Config file, `jargonlint.toml` by default |
| `-f, --format FORMAT` | `stylish` (default), `compact` or `unix` |
| `--ignore-pattern GLOB` | Skip more files; repeat as needed |
| `-o, --output-file PATH` | Write the report to a file |
| `--stdin` | Lint text from stdin |
| `--stdin-filename PATH` | Name for stdin text in the report |

Exit code 0 means clean, 1 means findings, and 2 means a config, read or
write error.

## Config

Each setting has a default in `assets/defaults.toml`. A key in
`jargonlint.toml` overrides the default, and a flag overrides both.

| Key | Default | Flag |
| --- | --- | --- |
| `format` | `stylish` | `-f, --format` |
| `min_word_length` | `4` | `--min-word-length` |
| `snippet_chars` | `60` | `--snippet-chars` |
| `readability.grade` | `9` | `--grade` |
| `readability.threshold` | `3` | `--threshold` |
| `readability.min_words` | `5` | `--min-words` |
| `readability.files` | none | |
| `exclude`, `symbols` | none | |

`include` and `words` must be set in the config.
