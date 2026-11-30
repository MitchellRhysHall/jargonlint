use std::path::PathBuf;

use clap::Args;

use crate::models::Str;

#[derive(Args, Debug)]
pub struct Input {
    #[arg(short, long, value_name = "PATH", help = "Use this config file")]
    pub config: Option<PathBuf>,
    #[arg(
        long = "ignore-pattern",
        value_name = "GLOB",
        help = "Skip files matching this glob, on top of the config exclude list"
    )]
    pub ignore_patterns: Vec<Str>,
    #[arg(conflicts_with = "stdin", help = "Files and folders to lint")]
    pub paths: Vec<PathBuf>,
    #[arg(long, help = "Lint text read from stdin")]
    pub stdin: bool,
    #[arg(
        long,
        value_name = "PATH",
        requires = "stdin",
        help = "Path to report for stdin text; readability.include is matched against it"
    )]
    pub stdin_filename: Option<PathBuf>,
}
