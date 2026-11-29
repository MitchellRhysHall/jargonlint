use core::borrow::Borrow;
use core::cmp::Ordering;
use core::convert::Infallible;
use core::error::Error;
use core::fmt::{self, Display, Formatter, Write as _};
use core::hash::Hash;
use core::iter::Sum;
use core::mem;
use core::num::NonZeroUsize;
use core::ops::{Add, Deref, Div, Mul, Sub};
use core::str::FromStr;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};
use std::string::FromUtf8Error;

use crate::models::{
    AppError, Cause, FileFindings, FilePath, Finding, Format, LintResponse, Log, Num, Problem,
    Report, RunError, Set, Source, Str, StrBuf, TextRules,
};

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

    pub(crate) fn read_or_empty(self) -> AppError<Source> {
        match fs::read(&self.0) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Log::no_config(&self);
                self.decode(Ok(Vec::new()))
            }
            read => self.decode(read),
        }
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

impl Termination for LintResponse {
    fn report(self) -> ExitCode {
        match self {
            Self::Clean => ExitCode::SUCCESS,
            Self::Broken | Self::Findings => ExitCode::FAILURE,
            Self::Failed(code) => ExitCode::from(code),
        }
    }
}

impl Num {
    pub(crate) fn finite(value: Option<f64>, text: impl FnOnce() -> Str) -> AppError<Self> {
        value
            .filter(|value| value.is_finite())
            .map(Self)
            .ok_or_else(|| RunError::NotFinite { text: text() })
    }

    pub fn round(&self, scale: &Self) -> Self {
        Self(Div::div(Mul::mul(self.0, scale.0).round(), scale.0))
    }

    pub fn sqrt(&self) -> Self {
        Self(self.0.sqrt())
    }
}

impl<Rhs: Borrow<Self>> Add<Rhs> for Num {
    type Output = Self;

    fn add(self, rhs: Rhs) -> Self {
        Self(Add::add(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Add<Rhs> for &Num {
    type Output = Num;

    fn add(self, rhs: Rhs) -> Num {
        Num(Add::add(self.0, rhs.borrow().0))
    }
}

impl Clone for Num {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

impl Display for Num {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl<Rhs: Borrow<Self>> Div<Rhs> for Num {
    type Output = Self;

    fn div(self, rhs: Rhs) -> Self {
        Self(Div::div(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Div<Rhs> for &Num {
    type Output = Num;

    fn div(self, rhs: Rhs) -> Num {
        Num(Div::div(self.0, rhs.borrow().0))
    }
}

impl Eq for Num {}

impl From<usize> for Num {
    fn from(value: usize) -> Self {
        Self(u32::try_from(value).map_or_else(|_| f64::from(u32::MAX), f64::from))
    }
}

impl FromStr for Num {
    type Err = RunError;

    fn from_str(text: &str) -> AppError<Self> {
        Self::finite(text.parse().ok(), || Str::from(text))
    }
}

impl<Rhs: Borrow<Self>> Mul<Rhs> for Num {
    type Output = Self;

    fn mul(self, rhs: Rhs) -> Self {
        Self(Mul::mul(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Mul<Rhs> for &Num {
    type Output = Num;

    fn mul(self, rhs: Rhs) -> Num {
        Num(Mul::mul(self.0, rhs.borrow().0))
    }
}

impl Ord for Num {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialEq for Num {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<Rhs: Borrow<Self>> Sub<Rhs> for Num {
    type Output = Self;

    fn sub(self, rhs: Rhs) -> Self {
        Self(Sub::sub(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Sub<Rhs> for &Num {
    type Output = Num;

    fn sub(self, rhs: Rhs) -> Num {
        Num(Sub::sub(self.0, rhs.borrow().0))
    }
}

impl Sum for Num {
    fn sum<Iter>(iter: Iter) -> Self
    where
        Iter: Iterator<Item = Self>,
    {
        iter.fold(Self::from(usize::MIN), |total, value| total + value)
    }
}

impl Display for Problem<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Grade {
                mean,
                over,
                formulas,
                limit,
                sentence,
            } => write!(
                f,
                "grade {mean:.1} ({over}/{formulas} formulas over {limit}): \"{sentence}\""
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
                    let mut width = usize::MIN;
                    for found in &file.findings {
                        width = width.max(place(found)?);
                    }
                    writeln!(f, "{}", file.path)?;
                    for found in &file.findings {
                        let pad = width - place(found)?;
                        writeln!(
                            f,
                            "  {}:{}{:pad$}  error  {}",
                            found.line,
                            found.col,
                            <&str>::default(),
                            found.problem
                        )?;
                    }
                    writeln!(f)?;
                }
                let count: usize = self.files.iter().map(|file| file.findings.len()).sum();
                if count == NonZeroUsize::MIN.get() {
                    writeln!(f, "1 problem")?;
                }
                if count > NonZeroUsize::MIN.get() {
                    writeln!(f, "{count} problems")?;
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

    pub fn snippet(text: &str, chars: usize, ellipsis: char) -> Self {
        let mut short = StrBuf::new();
        text.chars().take(chars).for_each(|ch| short.push(ch));
        if text.chars().count() > chars {
            short.push(ellipsis);
        }
        short.take()
    }

    pub fn words(line: &str, rules: &TextRules) -> Vec<(usize, Self)> {
        let mut found = Vec::new();
        let mut current = StrBuf::new();
        let mut start = rules.first_col;
        let mut prev: Option<char> = None;
        let mut chars = line.chars().zip(rules.first_col..).peekable();
        while let Some((ch, col)) = chars.next() {
            let next = chars.peek().map(|&(after, _)| after);
            if ch == rules.escape && next.is_some_and(char::is_alphabetic) {
                take_word(&mut current, start, &mut found);
                let _: Option<(char, usize)> = chars.next();
                prev = None;
                continue;
            }
            let apostrophe = ch == rules.apostrophe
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
                start = col;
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

fn place(found: &Finding<'_>) -> Result<usize, fmt::Error> {
    let mut text = StrBuf::new();
    write!(text, "{}:{}", found.line, found.col)?;
    Ok(text.as_str().len())
}

fn take_word(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}
