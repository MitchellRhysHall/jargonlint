<p align="center"><img src="assets/img/words.svg" alt="jargonlint" width="400"></p>

# jargonlint

A fast lint for the words, symbols and grade of a text file.

Language models love jargon. They put rare words and hard text in code and
docs. It keeps them to a set list of English words and a top grade. It lints
this repo in 9 ms.

## How it checks

List the words you allow in `jargonlint.toml`. Each other word of four or more
letters is a hit.

Five formulas grade sentences. Each grade is a US school grade. A sentence
fails if three of them put it over 9. A sentence of four words or fewer has no
grade. A sentence of more than 25 words is a hit. So is one with more than one
of `not`, `no`, `never`, `none`, `nothing`, `nobody`, `nowhere`, `neither`,
`nor` and `cannot`, or of words that end in `n't`.

It checks the text in a file only if `readability.include` matches it. This
repo sets it to `**/*.md`, and `jargonlint init` sets it to that too.

## Install

```sh
cargo install jargonlint
```

### Agent skill

The plugin is in the `plugin` folder. With its skill, an agent can run the
lint and fix the hits. It has the same version as the crate. So each release
has a skill to match.

In Claude Code:

```sh
/plugin marketplace add MitchellRhysHall/jargonlint
/plugin install jargonlint@jargonlint
```

In GitHub Copilot CLI:

```sh
copilot plugin marketplace add MitchellRhysHall/jargonlint
copilot plugin install jargonlint@jargonlint
```

In Codex, add the list, then add the plugin from it:

```sh
codex plugin marketplace add MitchellRhysHall/jargonlint
```

For an agent that can read a skill folder, run:

```sh
npx skills add MitchellRhysHall/jargonlint
```

Then run `/jargonlint` in a repo. It sets up the config and has you pick the
rare words to drop. Then it writes a fix for each hit in plain English. Or copy
the `plugin/skills/jargonlint` folder. Put it in the skills folder of the
agent.

## Run it

```sh
jargonlint [OPTIONS] [PATH...]
jargonlint --stdin [--stdin-filename PATH] < file.md
```

| Option | Use |
| --- | --- |
| `-c, --config PATH` | Config file, `jargonlint.toml` by default |
| `-f, --format FORMAT` | `stylish` (default), `compact`, `unix` or `words` |
| `--ignore-pattern GLOB` | Skip more files; may repeat |
| `--list-files` | List the files to lint, one per line, and lint none |
| `-o, --output-file PATH` | Write the report to a file |
| `--stdin` | Lint text from stdin |
| `--stdin-filename PATH` | Name for stdin text in the report |

Each unknown word hit ends in `(text)` or `(name)`, as with `prune --uses`
below. With `-f words`, each word has one line. The line has the count, the
word, `name` or `text`, and the first use. It is `name` if any use is a name,
and if not it is `text`. The most used words come first. The rest of the hits
are in `unix` form. They are for each symbol and sentence.

Exit code 0 means clean, and 1 means hits. Exit code 2 means an error. It may
be a config, read or write error. A value out of range in the config is one
too. The error is `settings have invalid values`, and it names each bad key.

### Init

```sh
jargonlint init [-c PATH]
```

`init` writes a config file. It has each key you set the most, at its
default:

- `[files]`: `include`, `exclude` and the two byte skip settings.
- `[readability]`: `include`, set to the files it lints, so it checks their
  text. Then the four max settings: `max_grade`, `max_words`,
  `max_negative_words` and `max_file_bytes`.
- `[symbols]`: an empty `allowed` list.
- `[words]`: the two skip settings. Then an `allowed` list of the common
  words in the files, one per line.

If the file exists, it fails and keeps the file as it was. If it fails to read a file, it writes nothing. Next, run `jargonlint`
to find the other words you need.

The list has the top 2,807 words of 12dicts by Alan Beale. It has each form
of those words too. See `assets/12dicts/LICENSE` for its license.

To lint a folder named `init`, pass it as `./init`.

### Prune

```sh
jargonlint prune [--max-count COUNT] [--longer-than LENGTH] [--more-syllables-than COUNT]
                [--word WORD]... [--only-in GLOB]... [--has-base] [--only-text]
                [--uses] [-f FORMAT] [--dry-run] [-c PATH] [PATH...]
```

`prune` counts the uses of each word on the list, in the files it lints. It
prints each word and its count. The fewest come first. Then it drops each word
that has `COUNT` uses or fewer. It drops them from the `words.allowed` list in
the config. By default `COUNT` is 0, so only words with no use go. Pass a count
above 0 to drop rare words too. Then run `jargonlint` to find the files that
still use them. Words in
the `words.allowed` list don't count.

Pass `--longer-than LENGTH` to drop each word of more than `LENGTH` chars,
used or not. Pass `--more-syllables-than COUNT` to drop each long word, used or not. Long
means over `COUNT` syllables. Fog and SMOG call a word of 3 or more syllables
hard. So `2` drops each hard word. Pass `--word WORD` to drop only that word.
You can pass it more than once. Pass `--only-in GLOB` to drop words used only
in files that match it, as in `'tests/**'`. Those words are
simple to rename. Pass `--has-base` to drop each word with a base form on the
list. For one, it drops `exits` if `exit` is on the list. The `rules.prune.suffixes` key lists
the word ends to try. It only cuts the end, so `dropped` finds no base. Pass
`--only-text` to drop each word used only as text. Text is a string, a comment,
or a file that ends in `.md`, `.markdown` or `.txt`. Set the ends in
`rules.prune.text_ends`. A file that `readability.include` matches is text too.
A word used as a name in code is kept. With more than one flag, a word must
match each one to go.

Pass `--uses` to list each use of each word it drops. The uses come after the
counts. They are in the `-f` format. Each use ends in `(text)` or `(name)`. The
check is per line. So the mark may be off for a string or comment on two
lines. Set the marks in `rules.prune.comment_marks` and
`rules.prune.string_mark`. Pass `--dry-run` to count and list but keep the
config as it is.

To lint a folder named `prune`, pass it as `./prune`.

## Config

Each key has a default in `assets/defaults.toml`. A key in `jargonlint.toml` is
used in place of the default. A flag is used in place of both.

| Key | Default | Range | Flag |
| --- | --- | --- | --- |
| `files.include` | `**/*.md` | | |
| `files.exclude` | none | | |
| `files.skip_gitignored` | `true` | | |
| `files.skip_smaller_than_bytes` | `1` | 1 or more | |
| `files.skip_larger_than_bytes` | `1_048_576` | 1 or more | |
| `words.allowed` | none | | |
| `words.skip_shorter_than` | `4` | | `--skip-words-shorter-than` |
| `words.skip_longer_than` | `30` | 1 or more | `--skip-words-longer-than` |
| `symbols.allowed` | none | | |
| `readability.include` | none | | |
| `readability.max_grade` | `9` | | `--max-grade` |
| `readability.formulas_over_grade` | `3` | 1 to 5 | `--formulas-over-grade` |
| `readability.max_file_bytes` | `15_000` | 1 or more | |
| `readability.max_words` | `25` | 1 or more | |
| `readability.max_negative_words` | `1` | 0 means none | |
| `readability.skip_sentences_shorter_than` | `5` | | `--skip-sentences-shorter-than` |
| `output.format` | `stylish` | | `-f, --format` |
| `output.cut_quotes_longer_than` | `60` | 1 or more | `--cut-quotes-longer-than` |

In `[rules]`, `rounding_scale` must be at least 1 and `formulas.smog_sample`
at least 0. `formulas.polysyllable` and `syllables.min_per_word` must be at
least 1. `syllables.vowels` and `text.sentence_ends` must not be empty.

With `files.skip_gitignored = true`, it skips what git ignores.
Set it to `false` to lint them.

With no `jargonlint.toml`, the defaults apply. Then each word of 4 to 30
letters is a hit. Run `jargonlint init` to start from a list of common words.

### Text patterns

In `[rules.text]`, a regex finds the words, and the text to grade. The
defaults fit Markdown. Set new ones in `jargonlint.toml` to grade other files.

| Key | Use |
| --- | --- |
| `hide` | Text to drop before text is split into sentences, in order |
| `markup` | Text to drop from each line; text in `()` is kept |
| `heading` | A line that is its own paragraph |
| `starts` | A line that starts a new paragraph |
| `word` | One word; a match that starts with `\` is skipped |
