use core::error::Error as _;
use std::process::ExitCode;

use crate::{Cli, Io, LintController, LintService, report};

impl LintController {
    pub fn lint(cli: &Cli) -> ExitCode {
        let outcome = LintService::lint(cli).and_then(|findings| {
            let text = report(&findings, cli.format);
            match &cli.output_file {
                Some(path) => Io::write(path, &text)?,
                None => Io::stdout(&text),
            }
            Ok(findings.is_empty())
        });
        match outcome {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(1),
            Err(error) => {
                Io::stderr(&format!("jargonlint: {error}"));
                let mut cause = error.source();
                while let Some(inner) = cause {
                    Io::stderr(&format!("  caused by: {inner}"));
                    cause = inner.source();
                }
                ExitCode::from(2)
            }
        }
    }
}
