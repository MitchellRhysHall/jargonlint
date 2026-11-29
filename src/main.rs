use std::process::ExitCode;

use clap::Parser as _;
use jargonlint::{Cli, LintController};

fn main() -> ExitCode {
    LintController::lint(&Cli::parse())
}
