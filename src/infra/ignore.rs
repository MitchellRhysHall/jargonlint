use std::path;

use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;

use crate::models::{AppError, Cause, FilePath, FileRules, Globs, RunError, Str, StrBuf};

impl Globs {
    pub(crate) fn error(source: ignore::Error) -> RunError {
        RunError::Walk {
            source: Cause(Box::new(source)),
        }
    }

    pub fn matches(&self, path: &FilePath) -> bool {
        self.0.matched(&path.0, false).is_whitelist()
    }

    pub fn new(files: &FileRules, include: &[Str], exclude: &[Str]) -> AppError<Self> {
        let root = path::absolute(files.root.as_ref()).map_err(|source| RunError::Walk {
            source: Cause(Box::new(source)),
        })?;
        let mut builder = OverrideBuilder::new(root);
        for glob in include {
            let _: &mut OverrideBuilder = builder.add(glob).map_err(Self::error)?;
        }
        for glob in exclude {
            let mut negated = StrBuf::new();
            negated.push(files.negate);
            negated.push_str(glob);
            let _: &mut OverrideBuilder = builder.add(negated.as_str()).map_err(Self::error)?;
        }
        Ok(Self(builder.build().map_err(Self::error)?))
    }

    pub(crate) fn walk(self, files: &FileRules, paths: &[FilePath]) -> AppError<Vec<FilePath>> {
        let mut found = Vec::new();
        let Some((first, rest)) = paths.split_first() else {
            return Ok(found);
        };
        let mut walk = WalkBuilder::new(&first.0);
        for path in rest {
            let _: &mut WalkBuilder = walk.add(&path.0);
        }
        let skip = Str::from(files.skip.as_ref());
        let walker = walk
            .hidden(false)
            .filter_entry(move |entry| entry.file_name() != skip.as_ref())
            .overrides(self.0)
            .build();
        for entry in walker {
            let entry = entry.map_err(Self::error)?;
            if entry.file_type().is_some_and(|kind| !kind.is_dir()) {
                found.push(FilePath(entry.into_path()));
            }
        }
        Ok(found)
    }
}
