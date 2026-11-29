use crate::models::{Cli, Exit, FilePath, Log};
use crate::services::LintService;

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(cli: Cli) -> Exit {
        let builtin = match LintService::rules() {
            Ok(builtin) => builtin,
            Err(error) => {
                Log::failed(&error);
                return Exit::Broken;
            }
        };
        let Cli {
            format,
            mut input,
            output_file,
            overrides,
        } = cli;
        let config = match LintService::config(&mut input, overrides, &builtin) {
            Ok(config) => config,
            Err(error) => {
                Log::failed(&error);
                return Exit::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        match LintService::lint(format, input, output_file.map(FilePath), config) {
            Ok(true) => Exit::Clean,
            Ok(false) => Exit::Findings,
            Err(error) => {
                Log::failed(&error);
                Exit::Failed(failed)
            }
        }
    }
}
