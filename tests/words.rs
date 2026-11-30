use googletest::prelude::*;
use jargonlint::{FilePath, Lint, Problem, Rules, Set, SettingsRepo, Str, StrBuf, SyllableRepo};

const CASES: usize = 20_000;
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
const MAX_LEN: u64 = 24;

struct Rng(u64);

impl Rng {
    fn below(&mut self, limit: u64) -> Option<u64> {
        self.0 ^= self.0 << 13_u32;
        self.0 ^= self.0 >> 7_u32;
        self.0 ^= self.0 << 17_u32;
        self.0.checked_rem(limit)
    }

    fn line(&mut self) -> Option<Str> {
        let mut text = StrBuf::new();
        let size = u64::try_from(CHARS.len()).ok()?;
        for _ in 0..self.below(MAX_LEN)? {
            let at = usize::try_from(self.below(size)?).ok()?;
            text.push(*CHARS.get(at)?);
        }
        Some(text.take())
    }
}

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
        let boundary = prev.is_some_and(|before| {
            (before.is_lowercase() && ch.is_uppercase())
                || (before.is_uppercase()
                    && ch.is_uppercase()
                    && next.is_some_and(char::is_lowercase))
        });
        if boundary {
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

fn take(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}

#[gtest]
fn split_words_are_reported_lowercase() -> Result<()> {
    let lint = Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length: 4,
        prose: None,
        rules: SettingsRepo::rules().or_fail()?,
        snippet_chars: 60,
        symbols: Set::new(),
        words: Set::from([Str::from("parse")]),
    };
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
fn words_match_hand_split_on_many_lines() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length: 1,
        prose: None,
        rules: SettingsRepo::rules().or_fail()?,
        snippet_chars: 60,
        symbols: Set::new(),
        words: Set::new(),
    };
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut bad = Vec::new();
    for _ in 0..CASES {
        let line = rng.line().or_fail()?;
        let mut hand = expected(&line, &rules);
        hand.sort();
        let mut found = checked(&lint, &line);
        found.sort();
        if found != hand {
            bad.push((line, found, hand));
        }
    }
    verify_that!(bad.into_iter().take(5).collect::<Vec<_>>(), is_empty())
}
