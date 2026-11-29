use crate::{Cli, ConsoleRepo, Exit, FileRepo, LintController, LintService, report};

impl LintController {
    pub fn lint(cli: &Cli) -> Exit {
        let outcome = LintService::lint(cli).and_then(|findings| {
            let text = report(&findings, cli.format);
            match &cli.output_file {
                Some(path) => FileRepo::write(path, &text)?,
                None => ConsoleRepo::stdout(&text),
            }
            Ok(findings.is_empty())
        });
        match outcome {
            Ok(true) => Exit::Clean,
            Ok(false) => Exit::Findings,
            Err(error) => {
                ConsoleRepo::stderr(&format!("jargonlint: {error}"));
                for inner in error.causes() {
                    ConsoleRepo::stderr(&format!("  caused by: {inner}"));
                }
                Exit::Failed
            }
        }
    }
}
