use thiserror::Error;

use super::Cause;
use crate::models::FilePath;

#[derive(Debug, Error)]
pub enum RunError {
    #[error("cannot parse the built-in settings")]
    Builtin { source: Cause },
    #[error("cannot parse {path}")]
    Config { path: FilePath, source: Cause },
    #[error("cannot read {path}")]
    Read { path: FilePath, source: Cause },
    #[error("cannot list files")]
    Walk { source: Cause },
    #[error("cannot write {path}")]
    Write { path: FilePath, source: Cause },
}
