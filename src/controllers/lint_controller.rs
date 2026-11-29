use core::error::Error as _;
use std::fs;
use std::process::ExitCode;

use crate::{Cli, LintController, LintService, RunError, report};

impl LintController {
    pub fn lint(cli: &Cli) -> ExitCode {
        let outcome = LintService::lint(cli).and_then(|findings| {
            let text = report(&findings, cli.format);
            match &cli.output_file {
                Some(path) => fs::write(path, text).map_err(|source| RunError::Write {
                    path: path.clone(),
                    source,
                })?,
                None => print!("{text}"),
            }
            Ok(findings.is_empty())
        });
        match outcome {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(1),
            Err(error) => {
                eprintln!("jargonlint: {error}");
                let mut cause = error.source();
                while let Some(inner) = cause {
                    eprintln!("  caused by: {inner}");
                    cause = inner.source();
                }
                ExitCode::from(2)
            }
        }
    }
}
