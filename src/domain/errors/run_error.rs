use std::io;
use std::path::PathBuf;

use thiserror::Error;
use toml::de::Error as TomlError;

#[derive(Debug, Error)]
pub enum RunError {
    #[error("cannot parse {}", path.display())]
    Config { path: PathBuf, source: TomlError },
    #[error("cannot read {}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot list files")]
    Walk(#[from] ignore::Error),
    #[error("cannot write {}", path.display())]
    Write { path: PathBuf, source: io::Error },
}
