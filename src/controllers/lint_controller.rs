use crate::models::{Cli, Exit, Log};
use crate::services::LintService;

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(cli: Cli) -> Exit {
        match LintService::lint(cli) {
            Ok(true) => Exit::Clean,
            Ok(false) => Exit::Findings,
            Err(error) => {
                Log::failed(&error);
                Exit::Failed
            }
        }
    }
}
