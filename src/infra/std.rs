use core::error::Error;
use core::fmt::{self, Display, Formatter};
use core::hash::Hash;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};

use crate::{
    AppError, Cause, ConsoleRepo, Exit, FilePath, FileRepo, Finding, Globs, RunError, Set,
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

impl ConsoleRepo {
    pub(crate) fn read_stdin(path: &FilePath) -> AppError<String> {
        let mut text = String::new();
        let _: usize = io::stdin()
            .read_to_string(&mut text)
            .map_err(|source| RunError::Read {
                path: path.clone(),
                source: Cause(Box::new(source)),
            })?;
        Ok(text)
    }

    pub(crate) fn stdout(text: &str) -> AppError<()> {
        io::stdout()
            .lock()
            .write_all(text.as_bytes())
            .map_err(|source| RunError::Write {
                path: FilePath::from("-"),
                source: Cause(Box::new(source)),
            })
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

impl From<OsString> for FilePath {
    fn from(path: OsString) -> Self {
        Self(PathBuf::from(path))
    }
}

impl FileRepo {
    pub(crate) fn read(path: &FilePath) -> AppError<String> {
        fs::read_to_string(&path.0).map_err(|source| RunError::Read {
            path: path.clone(),
            source: Cause(Box::new(source)),
        })
    }

    pub(crate) fn walk(globs: &Globs, paths: &[FilePath]) -> AppError<Vec<FilePath>> {
        globs.walk(paths)
    }

    pub(crate) fn write(path: &FilePath, text: &str) -> AppError<()> {
        fs::write(&path.0, text).map_err(|source| RunError::Write {
            path: path.clone(),
            source: Cause(Box::new(source)),
        })
    }
}

impl Display for Finding {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}",
            self.path, self.line, self.col, self.message
        )
    }
}

impl RunError {
    pub(crate) fn causes(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut cause = self.source();
        while let Some(inner) = cause {
            found.push(inner.to_string());
            cause = inner.source();
        }
        found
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
