use thiserror::Error;

use super::Cause;
use crate::models::{FilePath, Str};

#[derive(Debug, Error)]
pub enum RunError {
    #[error("cannot parse the built-in settings")]
    Builtin { source: Cause },
    #[error("cannot parse {path}")]
    Config { path: FilePath, source: Cause },
    #[error("{path} already exists")]
    Exists { path: FilePath },
    #[error("{path} sets rules.exit_failed to {code}, which clean or hits use")]
    ExitFailed { path: FilePath, code: u8 },
    #[error("settings have invalid values")]
    Invalid { source: Cause },
    #[error("{path} has no words list to prune")]
    NoWords { path: FilePath },
    #[error("{text} is not a finite number")]
    NotFinite { text: Str },
    #[error("cannot read {path}")]
    Read { path: FilePath, source: Cause },
    #[error("cannot list files")]
    Walk { source: Cause },
    #[error("cannot write {path}")]
    Write { path: FilePath, source: Cause },
}
