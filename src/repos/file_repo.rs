use std::fs;

use ignore::WalkBuilder;

use crate::{AppError, Cause, FilePath, FileRepo, Globs, RunError};

impl FileRepo {
    pub(crate) fn read(path: &FilePath) -> AppError<String> {
        fs::read_to_string(&path.0).map_err(|source| RunError::Read {
            path: path.clone(),
            source: Cause(Box::new(source)),
        })
    }

    pub(crate) fn walk(globs: &Globs, paths: &[FilePath]) -> AppError<Vec<FilePath>> {
        let mut found = Vec::new();
        let Some((first, rest)) = paths.split_first() else {
            return Ok(found);
        };
        let mut walk = WalkBuilder::new(&first.0);
        for path in rest {
            let _: &mut WalkBuilder = walk.add(&path.0);
        }
        let walker = walk
            .hidden(false)
            .filter_entry(|entry| entry.file_name() != ".git")
            .overrides(globs.0.clone())
            .build();
        for entry in walker {
            let entry = entry.map_err(Globs::error)?;
            if entry.file_type().is_some_and(|kind| !kind.is_dir()) {
                found.push(FilePath(entry.into_path()));
            }
        }
        Ok(found)
    }

    pub(crate) fn write(path: &FilePath, text: &str) -> AppError<()> {
        fs::write(&path.0, text).map_err(|source| RunError::Write {
            path: path.clone(),
            source: Cause(Box::new(source)),
        })
    }
}
