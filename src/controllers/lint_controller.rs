use crate::models::{LintRequest, LintResponse};
use crate::services::LintService;

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(request: LintRequest) -> LintResponse {
        LintService::lint(request)
    }
}
