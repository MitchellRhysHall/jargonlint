use std::fs;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

use crate::{AppError, FileRepo, Globs, RunError};

impl FileRepo {
    pub(crate) fn read(path: &Path) -> AppError<String> {
        fs::read_to_string(path).map_err(|source| RunError::Read {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }

    pub(crate) fn walk(globs: &Globs, paths: &[PathBuf]) -> AppError<Vec<PathBuf>> {
        let mut found = Vec::new();
        let Some((first, rest)) = paths.split_first() else {
            return Ok(found);
        };
        let mut walk = WalkBuilder::new(first);
        for path in rest {
            let _: &mut WalkBuilder = walk.add(path);
        }
        let walker = walk
            .hidden(false)
            .filter_entry(|entry| entry.file_name() != ".git")
            .overrides(globs.0.clone())
            .build();
        for entry in walker {
            let entry = entry.map_err(Globs::error)?;
            if entry.file_type().is_some_and(|kind| !kind.is_dir()) {
                found.push(entry.into_path());
            }
        }
        Ok(found)
    }

    pub(crate) fn write(path: &Path, text: &str) -> AppError<()> {
        fs::write(path, text).map_err(|source| RunError::Write {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }
}
