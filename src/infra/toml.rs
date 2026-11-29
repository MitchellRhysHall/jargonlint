use std::path::Path;

use crate::{AppError, Config, RunError};

impl Config {
    pub(crate) fn parse(text: &str, path: &Path) -> AppError<Self> {
        toml::from_str(text).map_err(|source| RunError::Config {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }
}
