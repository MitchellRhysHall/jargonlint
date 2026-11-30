use googletest::prelude::*;
use jargonlint::{
    FilePath, Globs, Lint, Num, Problem, Prose, ReadingLevel, Rules, Sentence, Set, SettingsRepo,
    Str, StrBuf, SyllableRepo,
};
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
const TOKENS: [&str; 24] = [
    "# ",
    "- ",
    "1. ",
    "```",
    "~~~",
    "    ",
    "| a | b |",
    "<b>",
    "</div>",
    "`code`",
    "[x](y)",
    "https://x.io",
    "_a_",
    "__b__",
    "word ",
    "Some ",
    "text",
    ". ",
    "? ",
    "! ",
    "",
    "\t",
    "---",
    "\u{e9}t\u{e9} ",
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

fn joined<Part>(parts: &[Part], sep: &str) -> Str
where
    Part: AsRef<str>,
{
    let mut text = StrBuf::new();
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            text.push_str(sep);
        }
        text.push_str(part.as_ref());
    }
    text.take()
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

fn lint(min_word_length: usize, words: Set<Str>, prose: Option<Prose>) -> Result<Lint> {
    Ok(Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length,
        prose,
        rules: SettingsRepo::rules().or_fail()?,
        snippet_chars: 60,
        symbols: Set::new(),
        words,
    })
}

fn markdown() -> BoxedStrategy<Vec<Str>> {
    let token = select(TOKENS.as_slice());
    vec(
        vec(token, 0..6_usize).prop_map(|tokens| joined(&tokens, "")),
        0..12_usize,
    )
    .boxed()
}

fn multi_line() -> BoxedStrategy<Str> {
    prop_oneof![
        vec(line(), 0..6_usize).prop_map(|lines| joined(&lines, "\n")),
        vec("\\PC{0,30}", 0..6_usize).prop_map(|lines| joined(&lines, "\n")),
        markdown().prop_map(|lines| joined(&lines, "\n")),
        markdown().prop_map(|lines| joined(&lines, "\r\n")),
    ]
    .boxed()
}

fn prose(rules: &Rules) -> Result<Prose> {
    Ok(Prose {
        files: Globs::new(&rules.files, &[Str::from("*.md")], &[]).or_fail()?,
        grade: Num::from(0),
        min_words: 1,
        threshold: 0,
    })
}

fn prose_lines() -> BoxedStrategy<Vec<Str>> {
    let word = "[a-z]{1,8}[.?!]?";
    vec(
        vec(word, 0..8_usize).prop_map(|words| joined(&words, " ")),
        0..10_usize,
    )
    .boxed()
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
    let lint = lint(4, Set::from([Str::from("parse")]), None)?;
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
    let lint = lint(1, Set::new(), None)?;
    verify_that!(
        checked(&lint, "a\u{1c5}"),
        eq(&vec![(1, Str::from("a\u{1c6}"))])
    )
}

#[gtest]
fn words_match_the_hand_split() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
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

#[gtest]
fn check_never_panics_and_grades_are_finite() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), Some(prose(&rules)?))?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            for found in lint.check(FilePath::from("a.md"), &text).findings {
                if let Problem::Grade {
                    mean,
                    over,
                    formulas,
                    limit,
                    sentence,
                } = found.problem
                {
                    verify_that!(mean.0.is_finite(), eq(true))?;
                    verify_that!(limit.0.is_finite(), eq(true))?;
                    verify_that!(over, le(formulas))?;
                    verify_that!(sentence.is_empty(), eq(false))?;
                }
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_finds_lines_in_range() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let first = rules.text.first_line;
    let lint = lint(1, Set::new(), Some(prose(&rules)?))?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let count = text.lines().count();
            for found in lint.check(FilePath::from("a.md"), &text).findings {
                verify_that!(found.line, ge(first))?;
                verify_that!(found.line, lt(first + count))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_stable_lowercase_words_of_min_length() -> Result<()> {
    let lints = (0..8_usize)
        .map(|min| lint(min, Set::new(), None))
        .collect::<Result<Vec<Lint>>>()?;
    TestRunner::new(config())
        .run(&(multi_line(), 0..lints.len()), |(text, at)| {
            let lint = lints.get(at).or_fail()?;
            for found in lint.check(FilePath::from("a.txt"), &text).findings {
                if let Problem::UnknownWord(word) = found.problem {
                    verify_that!(Str::lowercase(&word), eq(&word))?;
                    verify_that!(word.chars().count(), ge(lint.min_word_length))?;
                }
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_each_word_as_its_lowercase() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let mut want: Vec<Str> = text
                .lines()
                .flat_map(|row| rules.text.words(row))
                .map(|(_, piece)| Str::lowercase(piece))
                .collect();
            want.sort();
            let mut found: Vec<Str> = checked(&lint, &text)
                .into_iter()
                .map(|(_, word)| word)
                .collect();
            found.sort();
            verify_that!(found, eq(&want))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_each_non_ascii_symbol_once() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let mut want = Vec::new();
            for (row, number) in text.lines().zip(rules.text.first_line..) {
                for (ch, col) in row.chars().zip(rules.text.first_col..) {
                    if !ch.is_ascii() {
                        want.push((number, col, ch));
                    }
                }
            }
            let found: Vec<(usize, usize, char)> = lint
                .check(FilePath::from("a.txt"), &text)
                .findings
                .into_iter()
                .filter_map(|found| {
                    if let Problem::Symbol(ch) = found.problem {
                        Some((found.line, found.col, ch))
                    } else {
                        None
                    }
                })
                .collect();
            verify_that!(found, eq(&want))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sentences_are_trimmed_and_in_line_order() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let first = rules.text.first_line;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let count = text.split(rules.text.newline).count();
            let mut last = first;
            for sentence in Sentence::parse(&text, &rules.text) {
                verify_that!(sentence.text.as_ref(), eq(sentence.text.trim()))?;
                verify_that!(sentence.text.chars().any(char::is_alphabetic), eq(true))?;
                verify_that!(sentence.line, ge(last))?;
                verify_that!(sentence.line, lt(first + count))?;
                last = sentence.line;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sentences_keep_plain_prose_words() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&prose_lines(), |lines| {
            let text = joined(&lines, "\n");
            let sentences = Sentence::parse(&text, &rules.text);
            let found: Vec<&str> = sentences
                .iter()
                .flat_map(|sentence| sentence.text.split_whitespace())
                .collect();
            let want: Vec<&str> = text.split_whitespace().collect();
            verify_that!(found, eq(&want))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sentences_are_the_same_for_crlf_and_lf() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&markdown(), |lines| {
            let lf = Sentence::parse(&joined(&lines, "\n"), &rules.text);
            let crlf = Sentence::parse(&joined(&lines, "\r\n"), &rules.text);
            verify_that!(crlf, eq(&lf))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn strip_keeps_the_line_count() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let text_rules = &rules.text;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let lines = text.matches(text_rules.newline).count();
            for pattern in text_rules.hide.iter().chain(&text_rules.markup) {
                let kept = pattern.strip(&text, text_rules);
                verify_that!(kept.matches(text_rules.newline).count(), eq(lines))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn grades_are_five_finite_numbers() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&line(), |text| {
            let grades = ReadingLevel::grades(&text, SyllableRepo::dictionary(), &rules);
            verify_that!(grades.len(), eq(5))?;
            verify_that!(grades.iter().all(|grade| grade.0.is_finite()), eq(true))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn syllables_stay_between_least_and_letters() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let least = rules.syllables.least;
    TestRunner::new(config())
        .run(&prop_oneof!["[a-z]{1,20}", "zq[a-z]{0,18}"], |word| {
            let count =
                ReadingLevel::syllables(&word, SyllableRepo::dictionary(), &rules.syllables);
            verify_that!(count, ge(least))?;
            if word.starts_with("zq") {
                verify_that!(count, le(least.max(word.len())))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn lowercase_matches_char_lowercase() -> Result<()> {
    TestRunner::new(config())
        .run(&line(), |text| {
            let mut want = StrBuf::new();
            text.chars()
                .flat_map(char::to_lowercase)
                .for_each(|ch| want.push(ch));
            verify_that!(Str::lowercase(&text).as_ref(), eq(want.as_str()))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn snippet_cuts_long_text_only() -> Result<()> {
    TestRunner::new(config())
        .run(&(line(), 0..50_usize), |(text, chars)| {
            let cut = Str::snippet(&text, chars, '~');
            let mut head = StrBuf::new();
            text.chars().take(chars).for_each(|ch| head.push(ch));
            if text.chars().count() > chars {
                head.push('~');
            }
            verify_that!(cut.as_ref(), eq(head.as_str()))?;
            Ok(())
        })
        .or_fail()
}
