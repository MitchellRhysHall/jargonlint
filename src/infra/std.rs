use core::convert::Infallible;
use core::error::Error;
use core::fmt::{self, Display, Formatter};
use core::hash::Hash;
use core::mem;
use core::ops::Deref;
use core::str::FromStr;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufWriter, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};
use std::string::FromUtf8Error;
use std::sync::LazyLock;

use crate::models::{
    AppError, Cause, Dictionary, Exit, FileFindings, FilePath, Finding, Format, Lazy, Num, Problem,
    ReadingLevel, Report, RunError, Set, Source, Str, StrBuf,
};

const SNIPPET_CHARS: usize = 60;

impl Display for Cause {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl Error for Cause {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}

impl Dictionary {
    pub(crate) fn level(&self, sentence: &str) -> ReadingLevel {
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        ReadingLevel {
            letters: Num::from(
                words
                    .iter()
                    .map(|word| word.chars().filter(|ch| ch.is_alphabetic()).count())
                    .sum::<usize>(),
            ),
            polysyllables: Num::from(
                words
                    .iter()
                    .filter(|word| self.syllables(word) >= 3)
                    .count(),
            ),
            syllables: Num::from(words.iter().map(|word| self.syllables(word)).sum::<usize>()),
            words: Num::from(words.len().max(1)),
        }
    }

    pub fn syllables(&self, word: &str) -> usize {
        match self.0.get(Str::lowercase(word).as_ref()) {
            Some(&count) => count,
            None => estimate(word),
        }
    }
}

impl FromIterator<(&'static str, usize)> for Dictionary {
    fn from_iter<Iter>(iter: Iter) -> Self
    where
        Iter: IntoIterator<Item = (&'static str, usize)>,
    {
        let mut words = HashMap::new();
        for (word, count) in iter {
            let _: &mut usize = words.entry(word).or_insert(count);
        }
        Self(words)
    }
}

impl Termination for Exit {
    fn report(self) -> ExitCode {
        match self {
            Self::Clean => ExitCode::SUCCESS,
            Self::Findings => ExitCode::from(1),
            Self::Failed => ExitCode::from(2),
        }
    }
}

impl<'lint> FileFindings<'lint> {
    pub fn new(path: FilePath, mut findings: Vec<Finding<'lint>>) -> Self {
        findings.sort();
        Self { path, findings }
    }
}

impl FilePath {
    fn decode(self, read: io::Result<Vec<u8>>) -> AppError<Source> {
        let text = read
            .map_err(|source| Cause(Box::new(source)))
            .and_then(|bytes| Str::from_utf8(bytes).map_err(|source| Cause(Box::new(source))));
        match text {
            Ok(text) => Ok(Source { path: self, text }),
            Err(source) => Err(RunError::Read { path: self, source }),
        }
    }

    pub(crate) fn read(self) -> AppError<Source> {
        let read = fs::read(&self.0);
        self.decode(read)
    }

    pub(crate) fn read_stdin(self) -> AppError<Source> {
        let mut bytes = Vec::new();
        let read = io::stdin().read_to_end(&mut bytes).map(|_| bytes);
        self.decode(read)
    }

    pub(crate) fn write(self, report: &Report<'_>) -> AppError<()> {
        let written = File::create(&self.0).and_then(|file| {
            let mut out = BufWriter::new(file);
            write!(out, "{report}")?;
            out.flush()
        });
        written.map_err(|source| RunError::Write {
            path: self,
            source: Cause(Box::new(source)),
        })
    }

    pub(crate) fn write_stdout(self, report: &Report<'_>) -> AppError<()> {
        let mut out = io::stdout().lock();
        write!(out, "{report}")
            .and_then(|()| out.flush())
            .map_err(|source| RunError::Write {
                path: self,
                source: Cause(Box::new(source)),
            })
    }
}

impl Display for FilePath {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0.display(), f)
    }
}

impl From<&str> for FilePath {
    fn from(path: &str) -> Self {
        Self(PathBuf::from(path))
    }
}

impl<Item> Lazy<Item> {
    pub(crate) const fn new(init: fn() -> Item) -> Self {
        Self(LazyLock::new(init))
    }
}

impl<Item> Deref for Lazy<Item> {
    type Target = Item;

    fn deref(&self) -> &Item {
        &self.0
    }
}

impl Display for Problem<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Grade {
                mean,
                over,
                limit,
                sentence,
            } => write!(
                f,
                "grade {mean:.1} ({over}/{} formulas over {limit}): \"{}\"",
                ReadingLevel::FORMULAS,
                snippet(sentence)
            ),
            Self::Symbol(symbol) => write!(f, "symbol '{symbol}' not allowed"),
            Self::UnknownWord(word) => write!(f, "unknown word \"{word}\""),
        }
    }
}

impl Display for Report<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let all = self
            .files
            .iter()
            .flat_map(|file| file.findings.iter().map(move |found| (&file.path, found)));
        match self.format {
            Format::Compact => {
                for (path, found) in all {
                    writeln!(
                        f,
                        "{path}: line {}, col {}, Error - {}",
                        found.line, found.col, found.problem
                    )?;
                }
            }
            Format::Stylish => {
                for file in self.files {
                    let place = |found: &Finding<'_>| digits(found.line) + 1 + digits(found.col);
                    let width = file.findings.iter().map(place).fold(usize::MIN, usize::max);
                    writeln!(f, "{}", file.path)?;
                    for found in &file.findings {
                        let pad = width - place(found);
                        writeln!(
                            f,
                            "  {}:{}{:pad$}  error  {}",
                            found.line, found.col, "", found.problem
                        )?;
                    }
                    writeln!(f)?;
                }
                let count: usize = self.files.iter().map(|file| file.findings.len()).sum();
                match count {
                    0 => {}
                    1 => writeln!(f, "1 problem")?,
                    _ => writeln!(f, "{count} problems")?,
                }
            }
            Format::Unix => {
                for (path, found) in all {
                    writeln!(f, "{path}:{}:{}: {}", found.line, found.col, found.problem)?;
                }
            }
        }
        Ok(())
    }
}

impl<Item: Eq + Hash> Set<Item> {
    pub fn contains(&self, item: &Item) -> bool {
        self.0.contains(item)
    }

    pub fn new() -> Self {
        Self(HashSet::new())
    }
}

impl<Item: Eq + Hash> Default for Set<Item> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Item: Eq + Hash, const N: usize> From<[Item; N]> for Set<Item> {
    fn from(items: [Item; N]) -> Self {
        Self(HashSet::from(items))
    }
}

impl<Item: Eq + Hash> FromIterator<Item> for Set<Item> {
    fn from_iter<Iter>(iter: Iter) -> Self
    where
        Iter: IntoIterator<Item = Item>,
    {
        Self(iter.into_iter().collect())
    }
}

impl Str {
    pub fn from_utf8(bytes: Vec<u8>) -> Result<Self, FromUtf8Error> {
        String::from_utf8(bytes).map(Self)
    }

    pub fn lowercase(text: &str) -> Self {
        if !text.is_ascii() {
            return Self(text.chars().flat_map(char::to_lowercase).collect());
        }
        let mut lower = String::from(text);
        lower.make_ascii_lowercase();
        Self(lower)
    }

    pub fn words(line: &str) -> Vec<(usize, Self)> {
        let mut found = Vec::new();
        let mut current = StrBuf::new();
        let mut start = 0;
        let mut prev: Option<char> = None;
        let mut chars = line.chars().enumerate().peekable();
        while let Some((col, ch)) = chars.next() {
            let next = chars.peek().map(|&(_, after)| after);
            if ch == '\\' && next.is_some_and(char::is_alphabetic) {
                take_word(&mut current, start, &mut found);
                let _: Option<(usize, char)> = chars.next();
                prev = None;
                continue;
            }
            let apostrophe = ch == '\''
                && prev.is_some_and(char::is_alphabetic)
                && next.is_some_and(char::is_alphabetic);
            if !ch.is_alphabetic() && !apostrophe {
                take_word(&mut current, start, &mut found);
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
                take_word(&mut current, start, &mut found);
            }
            if current.is_empty() {
                start = col + 1;
            }
            current.push(ch);
            prev = Some(ch);
        }
        take_word(&mut current, start, &mut found);
        found
    }
}

impl AsRef<str> for Str {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl Clone for Str {
    fn clone(&self) -> Self {
        Self(String::from(self.0.as_str()))
    }
}

impl Deref for Str {
    type Target = str;

    fn deref(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for Str {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl From<&str> for Str {
    fn from(text: &str) -> Self {
        Self(String::from(text))
    }
}

impl FromStr for Str {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Infallible> {
        Ok(Self::from(text))
    }
}

impl PartialEq<str> for Str {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl StrBuf {
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub const fn new() -> Self {
        Self(String::new())
    }

    pub fn push(&mut self, ch: char) {
        self.0.push(ch);
    }

    pub fn push_str(&mut self, text: &str) {
        self.0.push_str(text);
    }

    pub fn take(&mut self) -> Str {
        Str(mem::take(&mut self.0))
    }
}

impl fmt::Write for StrBuf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0.push_str(s);
        Ok(())
    }
}

fn digits(value: usize) -> usize {
    value
        .checked_ilog10()
        .and_then(|log| usize::try_from(log).ok())
        .map_or(1, |log| log + 1)
}

fn estimate(word: &str) -> usize {
    let letters: Vec<char> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    let mut count = 0_usize;
    let mut prev_vowel = false;
    for &letter in &letters {
        let vowel = is_vowel(letter);
        if vowel && !prev_vowel {
            count += 1;
        }
        prev_vowel = vowel;
    }
    if letters.last() == Some(&'e') && count > 1 {
        count -= 1;
    }
    if let [.., before, 'e', 's' | 'd'] = letters.as_slice()
        && !is_vowel(*before)
        && !matches!(before, 's' | 'x' | 'z' | 'c' | 'g' | 'h' | 't' | 'd')
        && count > 1
    {
        count -= 1;
    }
    if let [.., before, 'l', 'e'] = letters.as_slice()
        && !is_vowel(*before)
    {
        count += 1;
    }
    count.max(1)
}

const fn is_vowel(letter: char) -> bool {
    matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn snippet(sentence: &str) -> Str {
    let mut short = StrBuf::new();
    sentence
        .chars()
        .take(SNIPPET_CHARS)
        .for_each(|ch| short.push(ch));
    if sentence.chars().count() > SNIPPET_CHARS {
        short.push('\u{2026}');
    }
    short.take()
}

fn take_word(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}
