use super::Cause;
use crate::models::{FilePath, Str};

#[derive(Debug)]
pub enum RunError {
    Builtin { source: Cause },
    Config { path: FilePath, source: Cause },
    Exists { path: FilePath },
    ExitFailed { path: FilePath, code: u8 },
    Invalid { source: Cause },
    NoWords { path: FilePath },
    NotFinite { text: Str },
    Read { path: FilePath, source: Cause },
    Walk { source: Cause },
    Write { path: FilePath, source: Cause },
}
