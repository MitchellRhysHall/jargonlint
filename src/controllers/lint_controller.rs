use crate::{Cli, ConsoleRepo, Exit, FileRepo, LintController, LintService, Log, report};

impl LintController {
    pub fn lint(cli: &Cli) -> Exit {
        let outcome = LintService::lint(cli).and_then(|findings| {
            let text = report(&findings, cli.format);
            match &cli.output_file {
                Some(path) => FileRepo::write(path, &text)?,
                None => ConsoleRepo::stdout(&text)?,
            }
            Ok(findings.is_empty())
        });
        match outcome {
            Ok(true) => Exit::Clean,
            Ok(false) => Exit::Findings,
            Err(error) => {
                Log::error(&format!("jargonlint: {error}"));
                for inner in error.causes() {
                    Log::error(&format!("  caused by: {inner}"));
                }
                Exit::Failed
            }
        }
    }
}
