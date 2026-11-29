use jargonlint::{Cli, Exit, LintController, Log};

fn main() -> Exit {
    Log::init();
    LintController::lint(&Cli::from_env())
}
