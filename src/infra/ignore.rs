use std::path;

use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;

use crate::models::{AppError, Cause, FilePath, FileRules, Files, Globs, RunError, Str, StrBuf};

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
            let mut pattern = StrBuf::new();
            pattern.push(files.negate);
            pattern.push_str(glob);
            let _: &mut OverrideBuilder = builder.add(pattern.as_str()).map_err(Self::error)?;
        }
        Ok(Self(builder.build().map_err(Self::error)?))
    }

    pub(crate) fn walk(
        self,
        include: &Self,
        files: &FileRules,
        config: &Files,
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        let mut found = Vec::new();
        let Some((first, rest)) = paths.split_first() else {
            return Ok(found);
        };
        let mut walk = WalkBuilder::new(&first.0);
        for path in rest {
            let _: &mut WalkBuilder = walk.add(&path.0);
        }
        let gitignore = config.skip_gitignored;
        let skip = Str::from(files.skip.as_ref());
        let entries = walk
            .hidden(false)
            .git_ignore(gitignore)
            .git_global(gitignore)
            .git_exclude(gitignore)
            .filter_entry(move |entry| entry.file_name() != skip.as_ref())
            .overrides(self.0)
            .build();
        for entry in entries {
            let entry = entry.map_err(Self::error)?;
            let named = entry.depth() == usize::MIN;
            if entry.path().is_file() {
                let bytes = entry.metadata().map_err(Self::error)?.len();
                if (config.skip_smaller_than_bytes > u64::MIN
                    && bytes < config.skip_smaller_than_bytes)
                    || (config.skip_larger_than_bytes > u64::MIN
                        && bytes > config.skip_larger_than_bytes)
                {
                    continue;
                }
                let path = FilePath(entry.into_path());
                if named || include.matches(&path) {
                    found.push(path);
                }
            }
        }
        Ok(found)
    }
}
