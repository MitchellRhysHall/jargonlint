use crate::models::{FilePath, LintRequest, LintResponse, Log};
use crate::services::LintService;

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(request: LintRequest) -> LintResponse {
        let builtin = match LintService::rules() {
            Ok(builtin) => builtin,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        let LintRequest {
            format,
            mut input,
            output_file,
            overrides,
        } = request;
        let config = match LintService::config(&mut input, overrides, &builtin) {
            Ok(config) => config,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        match LintService::lint(format, input, output_file.map(FilePath), config) {
            Ok(exit) => exit,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(failed)
            }
        }
    }
}
