use std::path::PathBuf;

use clap::Parser;

use crate::Format;

#[derive(Debug, Parser)]
#[command(
    version,
    about,
    after_help = "Exit code 0 means clean, 1 means findings, and 2 means a config, read or write error."
)]
pub struct Cli {
    #[arg(
        short,
        long,
        value_name = "PATH",
        default_value = "jargonlint.toml",
        help = "Use this config file"
    )]
    pub config: PathBuf,
    #[arg(short, long, value_enum, default_value_t = Format::Stylish, help = "Output format")]
    pub format: Format,
    #[arg(
        long = "ignore-pattern",
        value_name = "GLOB",
        help = "Skip files matching this glob, on top of the config exclude list"
    )]
    pub ignore_patterns: Vec<String>,
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write the report to this file instead of stdout"
    )]
    pub output_file: Option<PathBuf>,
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
