use ignore::overrides::OverrideBuilder;

use crate::{AppError, Cause, FilePath, Globs, RunError};

impl Globs {
    pub(crate) fn error(source: ignore::Error) -> RunError {
        RunError::Walk {
            source: Cause(Box::new(source)),
        }
    }

    pub fn matches(&self, path: &FilePath) -> bool {
        self.0.matched(&path.0, false).is_whitelist()
    }

    pub fn new(include: &[String], exclude: &[String]) -> AppError<Self> {
        let mut builder = OverrideBuilder::new(".");
        for glob in include {
            let _: &mut OverrideBuilder = builder.add(glob).map_err(Self::error)?;
        }
        for glob in exclude {
            let _: &mut OverrideBuilder = builder.add(&format!("!{glob}")).map_err(Self::error)?;
        }
        Ok(Self(builder.build().map_err(Self::error)?))
    }
}
