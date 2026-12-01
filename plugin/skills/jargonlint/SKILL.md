---
name: jargonlint
description: Run the jargonlint CLI on a repo, prune its word list with the user, and rewrite each hit in plain English at the target reading grade. Use it for /jargonlint, when a repo has a jargonlint.toml, when jargonlint fails in CI, to set up, run or prune jargonlint, or to rewrite text in plain English to a reading level.
---

# jargonlint

jargonlint checks text files. It finds words that are not on a list, and
sentences that are too hard to read. The list and the grade are in
`jargonlint.toml` at the repo root.

## Run /jargonlint

Do each step in order. If the user names paths, pass them to each command.

1. Run `jargonlint --version`. If it is not found, ask the user to run
   `cargo install jargonlint`, and end the run.
2. If the repo has no `jargonlint.toml`, run `jargonlint init`. It writes
   only the common words that some file uses. It sets the sentence checks
   to run on Markdown. Say to the user that it wrote the file.
3. Check which files the lint checks. Run `jargonlint --list-files` and
   `git ls-files`, and find the text files that only `git` lists.
   Group them by type, as in `*.sh` or `*.yml`.
   Run `jargonlint -f words PATHS` on each group to count its new words.
   Give the user a table of each group, with its count of files and of
   new words. Ask which globs to put in `files.include`. Ask the same of
   `readability.include` for files of plain text, as in `*.txt`.
4. Run `jargonlint -f words`. Each line is the count, the word, `name` or
   `text`, and its first use. A `name` word can go on the list. List those
   for the user and ask which to put in `words.allowed`. Each other hit is
   text to rewrite in step 7.
5. Run `jargonlint prune --dry-run --uses -f words --max-count 3 --only-text`.
   It lists rare words that only text uses, with the count and the first use.
   Give the user a table of those words, with a common word to use in place
   of each one. Ask which words to cut. Pass each one with `--word`, and run
   it once more with no `--dry-run`.
6. Run `jargonlint -f unix`. The words you cut are now hits.
7. Rewrite each hit with the rules in "Write plain English". Check new text
   with `--stdin --stdin-filename PATH` before you write it to the file.
   Do not drop any point from the old text. If no word on the list can make it,
   ask the user to put the word on the list.
8. Check if the text can pass a lower grade. Take `readability.max_grade` from
   `jargonlint.toml`, and run `jargonlint -f unix --max-grade N` with `N`
   one below it. Give the user the count of grade hits and a few of them,
   and ask if you can set the grade to `N`. If yes, set
   `readability.max_grade` to `N`, and ask the same for one grade lower.
   End at the first no. The new grade hits are text to fix in step 9.
9. Run `jargonlint` once more, and fix hits while it exits 1. At the end,
   list for the user:
   - the words you cut, which are the words you put after `--word`
   - the words you put on the list
   - the globs you put in `files.include` or `readability.include`
   - the grade at the start and at the end
   - the count of lines you changed
   - each hit left, and the reason for it

## Run it

```sh
jargonlint                     # each file that matches include
jargonlint docs/ src/main.rs   # only the paths you name
jargonlint -f unix             # one hit per line
jargonlint -f words            # one line per word, most used first
jargonlint --list-files        # the files it lints, and no lint
jargonlint --stdin --stdin-filename docs/NEW.md < text.md
```

Use `--stdin` to check text before you write it to a file. The name you pass
to `--stdin-filename` picks the rules, so use the path the file is to have.

Exit code 0 means clean, 1 means hits, and 2 means a config, read or write
error.

## Read the hits

With `-f unix`, each line is `path:line:col: problem`. A problem is one of:

- `unknown word "foo" (name)`: the word is not in the `words.allowed` list.
  It ends in `(name)` for a name in code, or `(text)` for text.
- `symbol 'x' not allowed`: the char is not ASCII or in
  `symbols.allowed`.
- `grade 9.2 (3/5 formulas over 7): "..."`: the sentence at this place is
  too hard to read.
- `too big (9120/8500 bytes)`: the file has more bytes than
  `readability.max_file_bytes`.
- `too long (31/25 words): "..."`: the sentence has more words than
  `readability.max_words`.
- `too many negative words (3/1): "..."`: the sentence has more of `not`,
  `no`, `never`, `none`, `nothing`, `nobody`, `nowhere`, `neither`, `nor`,
  `cannot` and words that end in `n't` than
  `readability.max_negative_words`.

Words in code and front matter count too. Only the grade skips code.

## Fix the hits

Fix the text, not the config.

- Unknown word: say the same with words on the list. Then check the
  text once more, as the new words may not be on the list.
- Symbol: use the plain ASCII form, as `-` in place of a long line.
- A sentence hit: rewrite the sentence with the rules below.

Put a word in `words.allowed` only when no other word can do, as with a name.
Name each word you put in to the user. Do not add paths to `files.exclude`, or
set a new grade, to hide a hit. Only the user can make that call.

## Write plain English

Use the rules below each time you write or rewrite text, in this order. The
sources for the rules are in `assets/plain-english/sources.txt` in the jargonlint repo.

1. Put the main point or the step first.
2. Write one step or one point per sentence.
3. Name the subject, then the verb, then the object.
4. Keep the subject near its verb.
5. Never put a clause within a clause.
6. Replace a rare word with a word on the list before you split a sentence.
7. Give each word one job only, in each place.
8. If a noun names an act, use the verb in its place.
9. Put the if part first: "If X, do Y."
10. Keep because, so, if and then. Never cut them to save words.
11. Use at most 20 words for a step, and 25 for other text. The lint
    checks the 25.
12. Say what to do. Use at most one "not" in a sentence. The lint checks
    this one.

The grade is a limit only. Do not cut a sentence into short parts
just to pass it, because the parts then drop the words that link them. If a sentence
must stay long, make it plain first. Then split it only where you can keep
the link.

Each pair below has a sentence, then the same sentence in plain English:

```text
The list is checked by the user.
The user checks the list.

The file that the job that the user ran wrote is empty.
The user ran a job. The job wrote an empty file.

Run a check of the words after an edit of the list.
Check the words after you edit the list.

It is not the case that the build is clean when the flag is not set.
The build fails when the flag is not set.
```

## Set it up

```sh
jargonlint init     # write jargonlint.toml with the common words in use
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
| `words.skip_shorter_than` | Shorter words are skipped |
| `symbols.allowed` | Chars that are not ASCII but are allowed |
| `files.include`, `files.exclude` | Globs of the files to lint |
| `files.skip_smaller_than_bytes`, `files.skip_larger_than_bytes` | Files outside this size are skipped; 1 and 1 MiB by default |
| `readability.include` | Globs of the files to grade |
| `readability.max_grade` | The top grade a sentence can have |
| `readability.max_file_bytes` | The most bytes a file in `readability.include` can have; 15,000 by default |
| `readability.max_words` | The most words a sentence can have; 1 or more |
| `readability.max_negative_words` | The most negative words a sentence can have; 0 means none |

Flags come first, then the config, then the defaults. See `jargonlint --help`
for each flag.
