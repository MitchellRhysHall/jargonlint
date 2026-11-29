use crate::models::{Cli, Exit, Log};
use crate::services::LintService;

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(cli: Cli) -> Exit {
        let rules = match LintService::rules() {
            Ok(rules) => rules,
            Err(error) => {
                Log::failed(&error);
                return Exit::Broken;
            }
        };
        let failed = rules.exit_failed;
        match LintService::lint(cli, rules) {
            Ok(true) => Exit::Clean,
            Ok(false) => Exit::Findings,
            Err(error) => {
                Log::failed(&error);
                Exit::Failed(failed)
            }
        }
    }
}
