use std::path::PathBuf;

use crate::{AppError, Cli, Config, Finding, Globs, Io, Lint, LintService};

impl LintService {
    pub(crate) fn lint(cli: &Cli) -> AppError<Vec<Finding>> {
        let mut config = Config::parse(&Io::read(&cli.config)?, &cli.config)?;
        config.exclude.extend(cli.ignore_patterns.iter().cloned());
        let mut findings = if cli.stdin {
            let path = cli
                .stdin_filename
                .clone()
                .unwrap_or_else(|| PathBuf::from("<text>"));
            let text = Io::read_stdin(&path)?;
            Lint::new(config)?.check(&path, &text)
        } else {
            let paths = Globs::new(&config.include, &config.exclude)?.walk(&cli.paths)?;
            let lint = Lint::new(config)?;
            let mut found = Vec::new();
            for path in paths {
                found.extend(lint.check(&path, &Io::read(&path)?));
            }
            found
        };
        findings.sort();
        Ok(findings)
    }
}
