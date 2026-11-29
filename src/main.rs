use jargonlint::{LintController, LintRequest, LintResponse, Log};

fn main() -> LintResponse {
    Log::init();
    LintController::lint(LintRequest::from_env())
}
