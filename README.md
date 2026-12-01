<p align="center"><img src="assets/img/words.svg" alt="jargonlint" width="400"></p>

# jargonlint

A fast linter of words, symbols and reading level for any text file.

Language models love jargon. They fill code and docs with rare words and hard
text. jargonlint keeps them to a set list of English words and a target
grade. It lints this repo in 9 ms.

## How it checks

List the words you allow in `jargonlint.toml`. Any other word of four or more
letters is a hit.

Five formulas each give a sentence a US school grade. A sentence fails when
three of them put it over 9. Sentences of four words or fewer get no grade.
A sentence of more than 25 words is a hit, and so is a sentence with more than
one negative word. The negative words are `not`, `no`, `never`, `none`,
`nothing`, `nobody`, `nowhere`, `neither`, `nor`, `cannot` and words that end
in `n't`.

Only files that match `readability.include` get the sentence checks. This
repo sets it to `**/*.md`, and `jargonlint init` sets it to that too.

## Install

```sh
cargo install jargonlint
```

### Agent skill

The plugin is in the `plugin` folder. With its skill, an agent can run
jargonlint and fix its hits. The plugin has the same version as the crate, so
each release has the skill that matches it.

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

In Codex, add the list, then install the plugin from it:

```sh
codex plugin marketplace add MitchellRhysHall/jargonlint
```

With any agent that can read a skill folder:

```sh
npx skills add MitchellRhysHall/jargonlint
```

Then run `/jargonlint` in a repo. It sets up the config, has you pick the rare
words to drop, and then writes each hit in plain English. Or copy the
`plugin/skills/jargonlint` folder into the skills folder that the
agent uses.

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
below. With `-f words`, each word has one line: its count, the word, `name` if
any use is a name or else `text`, and its first use. The most used words come
first. Symbol and sentence hits come after, in the `unix` form.

Exit code 0 means clean, 1 means hits, and 2 means a config, read or
write error. A value out of range is a config error. The error is
"settings have invalid values", and it names each bad key.

### Init

```sh
jargonlint init [-c PATH]
```

`init` writes a config file with the settings you set the most, at
their defaults:

- `[files]`: `include`, `exclude` and the two byte skip settings.
- `[readability]`: `include`, set to the files it lints so their sentences
  get checked. Then the four max settings: `max_grade`, `max_words`,
  `max_negative_words` and `max_file_bytes`.
- `[symbols]`: an empty `allowed` list.
- `[words]`: the two skip settings, then an `allowed` list of the common
  English words that the files it lints use, one per line.

If the file exists, it fails and keeps the file as it was. If it fails to read a file, it writes nothing. Next, run `jargonlint`
to find the other words you need.

The list has the 2,807 most common words of 12dicts by Alan Beale, with
each form of those words. See `assets/12dicts/LICENSE` for its license.

To lint a folder named `init`, pass it as `./init`.

### Prune

```sh
jargonlint prune [--max-count COUNT] [--longer-than LENGTH] [--more-syllables-than COUNT]
                [--word WORD]... [--only-in GLOB]... [--has-base] [--only-text]
                [--uses] [-f FORMAT] [--dry-run] [-c PATH] [PATH...]
```

`prune` counts each use of each allowed word in the files it lints. It
prints the words with their counts, fewest first. Then it drops the words
used `COUNT` times or fewer from the `words.allowed` list in the config. `COUNT` is 0
by default, so only unused words go. Pass a count above 0 to drop rare words
too, then run `jargonlint` to find the files that still use them. Words in
the `words.allowed` list don't count.

Pass `--longer-than LENGTH` to drop each word of more than `LENGTH` chars,
used or not. Pass `--more-syllables-than COUNT` to drop each word of more than
`COUNT` syllables, used or not. Fog and SMOG count a word of 3 syllables as
hard, so `2` drops each hard word. Pass `--word WORD` to drop only that word.
You can pass it more than once. Pass `--only-in GLOB` to drop each word that is
used only in files that match the glob, as in `'tests/**'`. Those words are
simple to rename. Pass `--has-base` to drop each word with a base form on the
list, as in `exits` when `exit` is on it. The `rules.prune.suffixes` key lists
the word ends to try. It only cuts the end, so `dropped` finds no base. Pass
`--only-text` to drop each word used only as text. Text is a file that ends
in `.md`, `.markdown` or `.txt` (set in `rules.prune.text_ends`), a file
`readability.include` matches, a string, or a comment. A word used
as a name in code is kept. With more than one flag, `prune` drops only the words
that match all of them.

Pass `--uses` to list each use of each word it drops. It prints them in the
`-f` format, after the counts. Each use ends in `(text)` or `(name)`. The check
is per line, so a string or comment over more than one line may get the other
mark. Set the marks in `rules.prune.comment_marks` and
`rules.prune.string_mark`. Pass `--dry-run` to count and list but keep the
config as it is.

To lint a folder named `prune`, pass it as `./prune`.

## Config

Each key has a default in `assets/defaults.toml`. A key in `jargonlint.toml`
overrides the default, and a flag overrides both.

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

In `[rules]`, `rounding_scale` must be at least 1, `formulas.smog_sample` at
least 0, `formulas.polysyllable` and `syllables.min_per_word` at least 1, and
`syllables.vowels` and `text.sentence_ends` must not be empty.

With `files.skip_gitignored = true`, files and folders that git ignores are skipped.
Set it to `false` to lint them.

With no `jargonlint.toml`, the defaults apply and each word of 4 to 30
letters is a hit. Run `jargonlint init` to start from a list of common words.

### Text patterns

Regex patterns in `[rules.text]` find the words, and the text to grade. The
defaults fit Markdown. Set new ones in `jargonlint.toml` to grade other files.

| Key | Use |
| --- | --- |
| `hide` | Text to drop before text is split into sentences, in order |
| `markup` | Text to drop from each line; text in `()` is kept |
| `heading` | A line that is its own paragraph |
| `starts` | A line that starts a new paragraph |
| `word` | One word; a match that starts with `\` is skipped |
