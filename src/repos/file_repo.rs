use std::fs;

use crate::{AppError, Cause, FilePath, FileRepo, Globs, RunError};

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
