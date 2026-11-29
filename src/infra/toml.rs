use crate::models::{AppError, Cause, Config, RunError, Source};

impl Config {
    pub(crate) fn parse(source: Source) -> AppError<Self> {
        toml::from_str(&source.text).map_err(|error| RunError::Config {
            path: source.path,
            source: Cause(Box::new(error)),
        })
    }
}
