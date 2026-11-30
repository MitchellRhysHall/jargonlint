---
name: jargonlint
description: Run the jargonlint CLI to check text for words that are not on the allowed list and for sentences over the reading grade, then fix each hit. Use it when a repo has a jargonlint.toml, when jargonlint fails in CI, or to set up, run or prune jargonlint.
---

# jargonlint

jargonlint checks text files. It finds words that are not on a list, and
sentences that are too hard to read. The list and the grade are in
`jargonlint.toml` at the repo root.

## Run it

```sh
jargonlint                     # each file that matches files.include
jargonlint docs/ src/main.rs   # only the paths you name
jargonlint -f unix             # one hit per line
jargonlint --stdin --stdin-filename docs/NEW.md < text.md
```

Use `--stdin` to check text before you write it to a file. The name you pass
to `--stdin-filename` picks the rules, so use the path the file is to have.

Exit code 0 means clean, 1 means hits, and 2 means a config, read or write
error.

## Read the hits

With `-f unix`, each line is `path:line:col: problem`. A problem is one of:

- `unknown word "foo"`: the word is not in the `words.allowed` list.
- `symbol 'x' not allowed`: the char is not ASCII and is not in
  `symbols.allowed`.
- `grade 9.2 (3/5 formulas over 7): "..."`: the sentence at this place is
  too hard to read.

Words in code and front matter count too. Only the grade skips code.

## Fix the hits

Fix the text, not the config.

- Unknown word: say the same with words on the list. Then check the
  text once more, as the new words may not be on the list.
- Symbol: use the plain ASCII form, as `-` in place of a long line.
- Grade: break the sentence in two, drop words, and use short words.

Put a word in `words.allowed` only when no other word can do, as with a name. Note to
the user each word you put in. Do not add paths to `files.exclude`, or set a new
grade, to hide a hit. Only the user can make that call.

## Set it up

```sh
jargonlint init     # write jargonlint.toml with a [words] table of common words
jargonlint          # find the words in use that are not on the list
jargonlint prune    # drop each word on the list that no file has
```

`init` fails if the file exists. `prune` can drop more words:

- `--max-count N`: words used `N` times or fewer (0 if no other flag)
- `--longer-than N`: words of more than `N` chars
- `--more-syllables-than N`: words of more than `N` syllables
- `--word WORD`: only this word; pass it more than once for more words
- `--only-in GLOB`: words used only in files that match, as in `'tests/**'`
- `--has-base`: words with a base form on the list, as in `exits` for `exit`
- `--only-text`: words used only as text, and never as a name in code

With more than one, it drops only the words that match each one.

Pass `--dry-run --uses` first. It prints the counts and each use of each word
to drop, with `(text)` or `(name)` at the end, and keeps the config as it is.
`-f` sets the format of the uses. Check the list with the user, then run it
with no `--dry-run`.

To lint a folder named `init` or `prune`, pass `./init` or `./prune`.

## Config

In `jargonlint.toml`, you are most apt to need:

| Key | Use |
| --- | --- |
| `words.allowed` | The allowed words |
| `words.skip_longer_than` | Longer words are skipped; 30 by default |
| `symbols.allowed` | Chars that are not ASCII but are allowed |
| `files.include`, `files.exclude` | Globs of the files to lint |
| `readability.include` | Globs of the files to grade |
| `readability.max_grade` | The top grade a sentence can have |

Flags come first, then the config, then the defaults. See `jargonlint --help`
for each flag.
