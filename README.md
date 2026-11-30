# jargonlint

A fast linter of words, symbols and reading level for any text file.

Language models love jargon. They fill code and docs with rare words and hard
text. jargonlint holds them to a fixed set of English words and a target
grade. It fails the build when they don't.

It lints this repo in 9 ms.

## How it works

List the words you allow in `jargonlint.toml`. Any other word of four or more
letters is a hit.

Five formulas each give a sentence a US school grade. A sentence
fails when three of them put it over 9. It skips sentences of four words or
fewer.

Grades only run on files that match `readability.files`. This repo sets it to
`**/*.md`.

## Install

```sh
cargo install jargonlint
```

### Agent skill

With `skills/jargonlint/SKILL.md`, an agent can run jargonlint and fix
its hits. Copy the `skills/jargonlint` folder into `.claude/skills/` in a
repo, or into `~/.claude/skills/` for each repo.

## Usage

```sh
jargonlint [OPTIONS] [PATH...]
jargonlint --stdin [--stdin-filename PATH] < file.md
```

| Option | Use |
| --- | --- |
| `-c, --config PATH` | Config file, `jargonlint.toml` by default |
| `-f, --format FORMAT` | `stylish` (default), `compact` or `unix` |
| `--ignore-pattern GLOB` | Skip more files; may repeat |
| `-o, --output-file PATH` | Write the report to a file |
| `--stdin` | Lint text from stdin |
| `--stdin-filename PATH` | Name for stdin text in the report |

Exit code 0 means clean, 1 means hits, and 2 means a config, read or
write error. A value out of range is a config error. The error is
"settings have invalid values", and it names each bad key.

### Init

```sh
jargonlint init [-c PATH]
```

`init` writes a config file with a `words` list of about 10,000 common
English words, one per line. If the file exists, it fails and leaves the file
as it was. Next, run `jargonlint` to find the other words you need, then run
`prune` to drop the ones never used.

The list holds the 2,807 most common words of 12dicts by Alan Beale, with
each form of those words. See `assets/12dicts/LICENSE` for its terms.

To lint a folder named `init`, pass it as `./init`.

### Prune

```sh
jargonlint prune [--max-count COUNT] [--longer-than LENGTH] [--more-syllables-than COUNT] [-c PATH] [PATH...]
```

`prune` counts each use of each allowed word in the files it lints.
It prints each word with its count, fewest first. Then it drops each word
used `COUNT` times or fewer from the `words` list in the config. The default
`COUNT` is 0, so only unused words go. Pass a count above 0 to drop rare words,
then run `jargonlint` to find the places that still use them.

Pass `--longer-than LENGTH` to drop each word with more than `LENGTH`
characters, used or not. Pass `--more-syllables-than COUNT` to drop each word
with more than `COUNT` syllables, used or not. Fog and SMOG count a word as
hard at 3 syllables, so `2` drops each hard word. With more than one flag, it drops only
the words that match all of them.

The list in the config is left out of the counts. To lint a folder named `prune`, pass
it as `./prune`.

## Config

Each key has a default in `assets/defaults.toml`. A key in
`jargonlint.toml` overrides the default, and a flag overrides both.

| Key | Default | Range | Flag |
| --- | --- | --- | --- |
| `format` | `stylish` | | `-f, --format` |
| `min_word_length` | `4` | | `--min-word-length` |
| `snippet_chars` | `60` | 1 or more | `--snippet-chars` |
| `readability.grade` | `9` | | `--grade` |
| `readability.threshold` | `3` | 1 to 5 | `--threshold` |
| `readability.min_words` | `5` | | `--min-words` |
| `gitignore` | `true` | | |
| `include` | `**/*.md` | | |
| `readability.files` | none | | |
| `exclude`, `symbols`, `words` | none | | |

In `[rules]`, `scale` must be at least 1, `formulas.smog_sample` at least 0,
`formulas.polysyllable` and `syllables.least` at least 1, and
`syllables.vowels` and `text.sentence_ends` must not be empty.

With `gitignore = true`, files and folders that git ignores are skipped. Set
it to `false` to lint them.

With no `jargonlint.toml`, the defaults apply and each word of four or more
letters is a hit. Run `jargonlint init` to start from a list of common words.

### Text patterns

Regex patterns in `[rules.text]` find words and text to grade. The defaults fit
Markdown. Set new ones in `jargonlint.toml` to grade other files.

| Key | Use |
| --- | --- |
| `hide` | Text to drop before text is split into sentences, in order |
| `markup` | Text to drop from each line; text in `()` is kept |
| `heading` | A line that is its own paragraph |
| `starts` | A line that starts a new paragraph |
| `word` | One word; a match that starts with `\` is skipped |
