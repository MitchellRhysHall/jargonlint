use core::error::Error as _;
use std::process::ExitCode;

use crate::{Cli, ConsoleRepo, FileRepo, LintController, LintService, report};

impl LintController {
    pub fn lint(cli: &Cli) -> ExitCode {
        let outcome = LintService::lint(cli).and_then(|findings| {
            let text = report(&findings, cli.format);
            match &cli.output_file {
                Some(path) => FileRepo::write(path, &text)?,
                None => ConsoleRepo::stdout(&text),
            }
            Ok(findings.is_empty())
        });
        match outcome {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(1),
            Err(error) => {
                ConsoleRepo::stderr(&format!("jargonlint: {error}"));
                let mut cause = error.source();
                while let Some(inner) = cause {
                    ConsoleRepo::stderr(&format!("  caused by: {inner}"));
                    cause = inner.source();
                }
                ExitCode::from(2)
            }
        }
    }
}
