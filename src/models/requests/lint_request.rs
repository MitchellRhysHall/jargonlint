use std::path::PathBuf;

use crate::models::{Command, Format};
use crate::models::{Input, Overrides};

#[derive(Debug)]
pub struct LintRequest {
    pub command: Option<Command>,
    pub format: Option<Format>,
    pub input: Input,
    pub list_files: bool,
    pub output_file: Option<PathBuf>,
    pub overrides: Overrides,
}
