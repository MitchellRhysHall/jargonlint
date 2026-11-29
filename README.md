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

Exit code 0 means clean, 1 means findings, and 2 means a config, read or
write error.
