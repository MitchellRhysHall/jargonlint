use std::path::PathBuf;

use clap::Parser;

use crate::models::Format;
use crate::models::{Input, Overrides};

#[derive(Debug, Parser)]
#[command(
    version,
    about,
    after_help = "Exit code 0 means clean, 1 means findings, and 2 means a config, read or write error."
)]
pub struct LintRequest {
    #[arg(short, long, value_enum, help = "Output format")]
    pub format: Option<Format>,
    #[command(flatten)]
    pub input: Input,
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write the report to this file instead of stdout"
    )]
    pub output_file: Option<PathBuf>,
    #[command(flatten)]
    pub overrides: Overrides,
}
