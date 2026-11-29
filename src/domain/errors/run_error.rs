use core::error::Error as StdError;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RunError {
    #[error("cannot parse {}", path.display())]
    Config {
        path: PathBuf,
        source: Box<dyn StdError + Send + Sync>,
    },
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        source: Box<dyn StdError + Send + Sync>,
    },
    #[error("cannot list files")]
    Walk {
        source: Box<dyn StdError + Send + Sync>,
    },
    #[error("cannot write {}", path.display())]
    Write {
        path: PathBuf,
        source: Box<dyn StdError + Send + Sync>,
    },
}
