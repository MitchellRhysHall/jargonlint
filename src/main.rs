use std::process::ExitCode;

use jargonlint::{Cli, LintController};

fn main() -> ExitCode {
    LintController::lint(&Cli::from_env())
}
