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
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};
use std::string::FromUtf8Error;

use crate::models::{
    AppError, Cause, FileHits, FileList, FilePath, Format, Hit, LintResponse, Log, Num, Problem,
    PruneFilter, PruneRules, Report, RunError, Set, Source, Str, StrBuf, Tally, UseKind,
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

impl<'lint> FileHits<'lint> {
    pub fn new(path: FilePath, mut hits: Vec<Hit<'lint>>) -> Self {
        hits.sort();
        Self { path, hits }
    }
}

impl Display for FileList<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for path in self.0 {
            writeln!(f, "{path}")?;
        }
        Ok(())
    }
}

impl FilePath {
    pub(crate) fn create(self, text: &str) -> AppError<Self> {
        let open = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.0);
        let written = match open {
            Ok(mut file) => file.write_all(text.as_bytes()).inspect_err(|_| {
                let _: Option<()> = fs::remove_file(&self.0).ok();
            }),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(RunError::Exists { path: self });
            }
            Err(error) => Err(error),
        };
        match written {
            Ok(()) => Ok(self),
            Err(source) => Err(RunError::Write {
                path: self,
                source: Cause(Box::new(source)),
            }),
        }
    }

    fn decode(self, read: io::Result<Vec<u8>>) -> AppError<Source> {
        let text = read
            .map_err(|source| Cause(Box::new(source)))
            .and_then(|bytes| Str::from_utf8(bytes).map_err(|source| Cause(Box::new(source))));
        match text {
            Ok(text) => Ok(Source { path: self, text }),
            Err(source) => Err(RunError::Read { path: self, source }),
        }
    }

    pub fn ends_in(&self, ends: &[Str]) -> bool {
        let path = self.0.as_os_str().as_encoded_bytes();
        ends.iter().any(|end| path.ends_with(end.as_bytes()))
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

    pub(crate) fn same(&self, other: &Self) -> bool {
        matches!(
            (fs::canonicalize(&self.0), fs::canonicalize(&other.0)),
            (Ok(left), Ok(right)) if left == right
        )
    }

    pub(crate) fn write<Text>(self, report: &Text) -> AppError<()>
    where
        Text: Display,
    {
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

    pub(crate) fn write_stdout<Text>(self, report: &Text) -> AppError<()>
    where
        Text: Display,
    {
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
            Self::Broken | Self::Hits => ExitCode::FAILURE,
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
            Self::Big { bytes, limit } => write!(f, "too big ({bytes}/{limit} bytes)"),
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
            Self::Long {
                words,
                limit,
                sentence,
            } => write!(f, "too long ({words}/{limit} words): \"{sentence}\""),
            Self::NegativeWords {
                count,
                limit,
                sentence,
            } => write!(
                f,
                "too many negative words ({count}/{limit}): \"{sentence}\""
            ),
            Self::Symbol(symbol) => write!(f, "symbol '{symbol}' not allowed"),
            Self::UnknownWord { word, kind } => write!(f, "unknown word \"{word}\" ({kind})"),
            Self::Use { word, kind } => write!(f, "use of \"{word}\" ({kind})"),
        }
    }
}

impl Display for Report<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let all = self
            .files
            .iter()
            .flat_map(|file| file.hits.iter().map(move |found| (&file.path, found)));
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
                    for found in &file.hits {
                        width = width.max(place(found)?);
                    }
                    writeln!(f, "{}", file.path)?;
                    for found in &file.hits {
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
                let count: usize = self.files.iter().map(|file| file.hits.len()).sum();
                if count == NonZeroUsize::MIN.get() {
                    writeln!(f, "1 problem")?;
                }
                if count > NonZeroUsize::MIN.get() {
                    writeln!(f, "{count} problems")?;
                }
            }
            Format::Words => {
                let mut words: HashMap<&Str, (usize, UseKind, &FilePath, usize)> = HashMap::new();
                let mut rest = Vec::new();
                for (path, found) in all {
                    let (Problem::UnknownWord { word, kind } | Problem::Use { word, kind }) =
                        &found.problem
                    else {
                        rest.push((path, found));
                        continue;
                    };
                    let entry =
                        words
                            .entry(word)
                            .or_insert((usize::MIN, UseKind::Text, path, found.line));
                    entry.0 += NonZeroUsize::MIN.get();
                    if *kind == UseKind::Name {
                        entry.1 = UseKind::Name;
                    }
                }
                let mut words: Vec<_> = words.into_iter().collect();
                words.sort_by(|left, right| right.1.0.cmp(&left.1.0).then(left.0.cmp(right.0)));
                for (word, (count, kind, path, line)) in words {
                    writeln!(f, "{count} {word} {kind} {path}:{line}")?;
                }
                for (path, found) in rest {
                    writeln!(f, "{path}:{}:{}: {}", found.line, found.col, found.problem)?;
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

impl Display for RunError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Builtin { source: _source } => write!(f, "cannot parse the builtin settings"),
            Self::Config {
                path,
                source: _source,
            } => write!(f, "cannot parse {path}"),
            Self::Exists { path } => write!(f, "{path} already exists"),
            Self::ExitFailed { path, code } => write!(
                f,
                "{path} sets rules.exit_failed to {code}, which clean or hits use"
            ),
            Self::Invalid { source: _source } => write!(f, "settings have invalid values"),
            Self::NoWords { path } => write!(f, "{path} has no words.allowed list"),
            Self::NotFinite { text } => write!(f, "{text} is not a finite number"),
            Self::Read {
                path,
                source: _source,
            } => write!(f, "cannot read {path}"),
            Self::Walk { source: _source } => write!(f, "cannot list files"),
            Self::Write {
                path,
                source: _source,
            } => write!(f, "cannot write {path}"),
        }
    }
}

impl Error for RunError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Builtin { source } | Self::Invalid { source } | Self::Walk { source } => {
                Some(source)
            }
            Self::Config {
                path: _path,
                source,
            }
            | Self::Read {
                path: _path,
                source,
            }
            | Self::Write {
                path: _path,
                source,
            } => Some(source),
            Self::Exists { path: _path } | Self::NoWords { path: _path } => None,
            Self::ExitFailed {
                path: _path,
                code: _code,
            } => None,
            Self::NotFinite { text: _text } => None,
        }
    }
}

impl<Item: Eq + Hash> Set<Item> {
    pub fn contains<Key>(&self, item: &Key) -> bool
    where
        Item: Borrow<Key>,
        Key: Eq + Hash + ?Sized,
    {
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

    pub fn offset(whole: &str, part: &str) -> usize {
        part.as_ptr().addr().saturating_sub(whole.as_ptr().addr())
    }

    pub fn snippet(text: &str, chars: usize, ellipsis: char) -> Self {
        let mut short = StrBuf::new();
        text.chars().take(chars).for_each(|ch| short.push(ch));
        if text.chars().count() > chars {
            short.push(ellipsis);
        }
        short.take()
    }
}

impl AsRef<str> for Str {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl Borrow<str> for Str {
    fn borrow(&self) -> &str {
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

impl<'words> Tally<'words> {
    pub fn add(&mut self, word: &str) {
        if let Some(count) = self.0.get_mut(word) {
            *count += NonZeroUsize::MIN.get();
        }
    }

    fn has_base(&self, word: &str, suffixes: &[Str]) -> bool {
        suffixes.iter().any(|suffix| {
            word.strip_suffix(suffix.as_ref())
                .is_some_and(|base| self.0.contains_key(base))
        })
    }

    pub fn matching<Count>(
        &self,
        filter: &PruneFilter,
        outside: &Self,
        rules: &PruneRules,
        syllables: Count,
    ) -> Set<&'words str>
    where
        Count: Fn(&str) -> usize,
    {
        let PruneFilter {
            has_base,
            max_count,
            longer_than,
            more_syllables_than,
            only_in,
            only_text,
            words,
        } = filter;
        let within = !only_in.is_empty() || *only_text;
        let max_count = max_count.or_else(|| {
            (!has_base
                && longer_than.is_none()
                && more_syllables_than.is_none()
                && !within
                && words.is_empty())
            .then_some(usize::MIN)
        });
        self.0
            .iter()
            .filter(|&(word, count)| {
                max_count.is_none_or(|max| *count <= max)
                    && longer_than.is_none_or(|length| word.chars().count() > length)
                    && more_syllables_than.is_none_or(|most| syllables(word) > most)
                    && (!within
                        || (*count > usize::MIN
                            && outside.0.get(word).is_none_or(|other| *other == usize::MIN)))
                    && (!has_base || self.has_base(word, &rules.suffixes))
                    && (words.is_empty()
                        || words.iter().any(|only| only.eq_ignore_ascii_case(word)))
            })
            .map(|(&word, _)| word)
            .collect()
    }

    pub fn new(words: &'words Set<Str>) -> Self {
        Self(
            words
                .0
                .iter()
                .map(|word| (word.as_ref(), usize::MIN))
                .collect::<HashMap<_, _>>(),
        )
    }
}

impl Display for Tally<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut sorted: Vec<(&&str, &usize)> = self.0.iter().collect();
        sorted.sort_by(|left, right| left.1.cmp(right.1).then_with(|| left.0.cmp(right.0)));
        for (word, count) in sorted {
            writeln!(f, "{count:>4} {word}")?;
        }
        Ok(())
    }
}

impl Display for UseKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name => write!(f, "name"),
            Self::Text => write!(f, "text"),
        }
    }
}

fn place(found: &Hit<'_>) -> Result<usize, fmt::Error> {
    let mut text = StrBuf::new();
    write!(text, "{}:{}", found.line, found.col)?;
    Ok(text.as_str().len())
}
