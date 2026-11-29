use core::error::Error;
use core::fmt::{self, Display, Formatter};
use core::hash::Hash;
use core::ops::Deref;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufWriter, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};
use std::sync::LazyLock;

use crate::domain::{FORMULAS, digits};
use crate::models::{
    AppError, Cause, Dictionary, Exit, FilePath, Finding, Format, Lazy, Problem, Report, RunError,
    Set, Source,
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

impl Dictionary {
    pub(crate) fn get(&self, word: &str) -> Option<usize> {
        self.0.get(word).copied()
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

impl FilePath {
    pub(crate) fn read(self) -> AppError<Source> {
        match fs::read_to_string(&self.0) {
            Ok(text) => Ok(Source { path: self, text }),
            Err(source) => Err(RunError::Read {
                path: self,
                source: Cause(Box::new(source)),
            }),
        }
    }

    pub(crate) fn read_stdin(self) -> AppError<Source> {
        let mut text = String::new();
        match io::stdin().read_to_string(&mut text) {
            Ok(_) => Ok(Source { path: self, text }),
            Err(source) => Err(RunError::Read {
                path: self,
                source: Cause(Box::new(source)),
            }),
        }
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
                snippet,
            } => write!(
                f,
                "grade {mean:.1} ({over}/{FORMULAS} formulas over {limit}): \"{snippet}\""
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
                    let width = file.findings.iter().map(place).max().unwrap_or_default();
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
