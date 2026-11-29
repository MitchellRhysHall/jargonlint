use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;

use crate::{AppError, Globs, RunError};

impl Globs {
    pub fn matches(&self, path: &Path) -> bool {
        self.0.matched(path, false).is_whitelist()
    }

    pub fn new(include: &[String], exclude: &[String]) -> AppError<Self> {
        let mut builder = OverrideBuilder::new(".");
        for glob in include {
            let _: &mut OverrideBuilder = builder.add(glob).map_err(walk_error)?;
        }
        for glob in exclude {
            let _: &mut OverrideBuilder = builder.add(&format!("!{glob}")).map_err(walk_error)?;
        }
        Ok(Self(builder.build().map_err(walk_error)?))
    }

    pub(crate) fn walk(&self, paths: &[PathBuf]) -> AppError<Vec<PathBuf>> {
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
            .overrides(self.0.clone())
            .build();
        for entry in walker {
            let entry = entry.map_err(walk_error)?;
            if entry.file_type().is_some_and(|kind| !kind.is_dir()) {
                found.push(entry.into_path());
            }
        }
        Ok(found)
    }
}

fn walk_error(source: ignore::Error) -> RunError {
    RunError::Walk {
        source: Box::new(source),
    }
}
