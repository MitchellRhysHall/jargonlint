# jargonlint

Check code and docs against a list of allowed words and symbols. It also
checks how hard each sentence is to read. One `jargonlint.toml` in the top folder sets it all.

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

Each setting has a default in `assets/defaults.toml`. A key in
`jargonlint.toml` wins over the default, and a flag wins over both.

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

The `[rules]` table sets the formulas and the syllable, text and file
rules. You can set each one in `jargonlint.toml` too. Only
`rules.files.config` keeps its default, because it names the config file.
An `exit_failed` of 0 or 1 is rejected.

Exit code 0 means clean, 1 means findings, and 2 means a config, read or
write error.
