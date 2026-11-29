use std::path::PathBuf;

use clap::Args;

use super::Str;

#[derive(Args, Debug)]
pub struct Input {
    #[arg(
        short,
        long,
        value_name = "PATH",
        default_value = "jargonlint.toml",
        help = "Use this config file"
    )]
    pub config: PathBuf,
    #[arg(
        long = "ignore-pattern",
        value_name = "GLOB",
        help = "Skip files matching this glob, on top of the config exclude list"
    )]
    pub ignore_patterns: Vec<Str>,
    #[arg(
        default_value = ".",
        conflicts_with = "stdin",
        help = "Files and folders to lint"
    )]
    pub paths: Vec<PathBuf>,
    #[arg(long, help = "Lint text read from stdin")]
    pub stdin: bool,
    #[arg(
        long,
        value_name = "PATH",
        requires = "stdin",
        help = "Path to report for stdin text; picks the readability files match"
    )]
    pub stdin_filename: Option<PathBuf>,
}
