use jargonlint::{Cli, Exit, LintController};

fn main() -> Exit {
    LintController::lint(&Cli::from_env())
}
