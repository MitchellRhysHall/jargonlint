use googletest::prelude::*;
use jargonlint::{FilePath, Lint, Problem, Rules, Set, SettingsRepo, Str, StrBuf, SyllableRepo};
use proptest::collection::vec;
use proptest::prelude::{BoxedStrategy, Just, Strategy as _, any, prop_oneof};
use proptest::sample::select;
use proptest::test_runner::{Config, TestCaseError, TestRunner};

const CHARS: [char; 24] = [
    'a',
    'b',
    'z',
    'A',
    'B',
    'Z',
    ' ',
    '\'',
    '\\',
    '_',
    '1',
    '.',
    '\u{e9}',
    '\u{c9}',
    '\u{df}',
    '\u{130}',
    '\u{131}',
    '\u{1c5}',
    '\u{3a3}',
    '\u{3c3}',
    '\u{3c2}',
    '\u{301}',
    '\u{4e2d}',
    '\u{1f600}',
];

fn checked(lint: &Lint, text: &str) -> Vec<(usize, Str)> {
    lint.check(FilePath::from("a.txt"), text)
        .findings
        .into_iter()
        .filter_map(|found| {
            if let Problem::UnknownWord(word) = found.problem {
                Some((found.col, word))
            } else {
                None
            }
        })
        .collect()
}

fn config() -> Config {
    Config {
        failure_persistence: None,
        ..Config::default()
    }
}

fn expected(line: &str, rules: &Rules) -> Vec<(usize, Str)> {
    let text = &rules.text;
    let mut found = Vec::new();
    let mut current = StrBuf::new();
    let mut start = text.first_col;
    let mut prev: Option<char> = None;
    let mut chars = line.chars().zip(text.first_col..).peekable();
    while let Some((ch, col)) = chars.next() {
        let next = chars.peek().map(|&(after, _)| after);
        if ch == text.escape && next.is_some_and(char::is_alphabetic) {
            take(&mut current, start, &mut found);
            let _: Option<(char, usize)> = chars.next();
            prev = None;
            continue;
        }
        let apostrophe = ch == '\''
            && prev.is_some_and(char::is_alphabetic)
            && next.is_some_and(char::is_alphabetic);
        if !ch.is_alphabetic() && !apostrophe {
            take(&mut current, start, &mut found);
            prev = None;
            continue;
        }
        if prev.is_some_and(|before| split_at(before, ch, next)) {
            take(&mut current, start, &mut found);
        }
        if current.is_empty() {
            start = col;
        }
        current.push(ch);
        prev = Some(ch);
    }
    take(&mut current, start, &mut found);
    found
}

fn line() -> BoxedStrategy<Str> {
    vec(tricky_char(), 0..40_usize)
        .prop_map(|chars| {
            let mut text = StrBuf::new();
            for ch in chars {
                text.push(ch);
            }
            text.take()
        })
        .boxed()
}

fn lint(min_word_length: usize, words: Set<Str>) -> Result<Lint> {
    Ok(Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length,
        prose: None,
        rules: SettingsRepo::rules().or_fail()?,
        snippet_chars: 60,
        symbols: Set::new(),
        words,
    })
}

fn split_at(before: char, ch: char, next: Option<char>) -> bool {
    (before.is_lowercase() && ch.is_uppercase())
        || (before.is_uppercase() && ch.is_uppercase() && next.is_some_and(char::is_lowercase))
}

fn take(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}

fn tricky_char() -> BoxedStrategy<char> {
    prop_oneof![
        8_u32 => select(CHARS.as_slice()),
        1_u32 => any::<char>().prop_filter("one line", |ch| !matches!(ch, '\n' | '\r')),
        1_u32 => Just('\u{1c5}'),
    ]
    .boxed()
}

#[gtest]
fn split_words_are_reported_lowercase() -> Result<()> {
    let lint = lint(4, Set::from([Str::from("parse")]))?;
    verify_that!(
        checked(&lint, "parseHTTPServer XMLHttpRequest"),
        eq(&vec![
            (6, Str::from("http")),
            (10, Str::from("server")),
            (20, Str::from("http")),
            (24, Str::from("request")),
        ])
    )
}

#[gtest]
fn titlecase_letter_is_reported_lowercase() -> Result<()> {
    let lint = lint(1, Set::new())?;
    verify_that!(
        checked(&lint, "a\u{1c5}"),
        eq(&vec![(1, Str::from("a\u{1c6}"))])
    )
}

#[gtest]
fn words_match_the_hand_split() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new())?;
    TestRunner::new(config())
        .run(&line(), |text| {
            if text.chars().any(|ch| {
                ch.is_alphabetic() != rules.text.word.is_match(ch.encode_utf8(&mut [0_u8; 4]))
            }) {
                return Err(TestCaseError::reject(
                    "std and regex disagree on Unicode version",
                ));
            }
            let mut hand = expected(&text, &rules);
            hand.sort();
            let mut found = checked(&lint, &text);
            found.sort();
            verify_that!(found, eq(&hand))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn words_never_hold_a_split_point() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&line(), |text| {
            for (_, piece) in rules.text.words(&text) {
                let chars: Vec<char> = piece.chars().collect();
                let split = chars.windows(2).enumerate().any(|(at, pair)| {
                    let next = chars.get(at + 2).copied();
                    matches!(pair, [before, ch] if split_at(*before, *ch, next))
                });
                verify_that!(split, eq(false))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn words_are_ordered_slices_at_their_columns() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let first = rules.text.first_col;
    TestRunner::new(config())
        .run(&line(), |text| {
            let mut end = first;
            for (col, piece) in rules.text.words(&text) {
                let size = piece.chars().count();
                verify_that!(size, gt(0))?;
                verify_that!(col, ge(end))?;
                let mut slice = StrBuf::new();
                text.chars()
                    .skip(col - first)
                    .take(size)
                    .for_each(|ch| slice.push(ch));
                verify_that!(slice.as_str(), eq(piece))?;
                end = col + size;
            }
            Ok(())
        })
        .or_fail()
}
