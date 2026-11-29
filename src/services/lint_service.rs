use std::path::PathBuf;

use crate::{AppError, Cli, Config, ConsoleRepo, FileRepo, Finding, Globs, Lint, LintService};

impl LintService {
    pub(crate) fn lint(cli: &Cli) -> AppError<Vec<Finding>> {
        let mut config = Config::parse(&FileRepo::read(&cli.config)?, &cli.config)?;
        config.exclude.extend(cli.ignore_patterns.iter().cloned());
        let mut findings = if cli.stdin {
            let path = cli
                .stdin_filename
                .clone()
                .unwrap_or_else(|| PathBuf::from("<text>"));
            let text = ConsoleRepo::read_stdin(&path)?;
            Lint::new(config)?.check(&path, &text)
        } else {
            let paths = FileRepo::walk(&Globs::new(&config.include, &config.exclude)?, &cli.paths)?;
            let lint = Lint::new(config)?;
            let mut found = Vec::new();
            for path in paths {
                found.extend(lint.check(&path, &FileRepo::read(&path)?));
            }
            found
        };
        findings.sort();
        Ok(findings)
    }
}
