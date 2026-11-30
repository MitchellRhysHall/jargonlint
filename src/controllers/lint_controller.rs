use crate::models::{Command, LintRequest, LintResponse};
use crate::services::{LintService, PruneService};

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(mut request: LintRequest) -> LintResponse {
        match request.command.take() {
            Some(Command::Prune(prune)) => PruneService::prune(prune),
            None => LintService::lint(request),
        }
    }
}
