use crate::{AppError, Cause, Config, FilePath, RunError};

impl Config {
    pub(crate) fn parse(text: &str, path: &FilePath) -> AppError<Self> {
        toml::from_str(text).map_err(|source| RunError::Config {
            path: path.clone(),
            source: Cause(Box::new(source)),
        })
    }
}
