use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

use crate::{AppError, Cli, Config, Finding, Lint, LintService, RunError, globs};

impl LintService {
    pub(crate) fn lint(cli: &Cli) -> AppError<Vec<Finding>> {
        let mut config: Config =
            toml::from_str(&read(&cli.config)?).map_err(|source| RunError::Config {
                path: cli.config.clone(),
                source,
            })?;
        config.exclude.extend(cli.ignore_patterns.iter().cloned());
        let mut findings = if cli.stdin {
            let path = cli
                .stdin_filename
                .clone()
                .unwrap_or_else(|| PathBuf::from("<text>"));
            let mut text = String::new();
            let _: usize =
                io::stdin()
                    .read_to_string(&mut text)
                    .map_err(|source| RunError::Read {
                        path: path.clone(),
                        source,
                    })?;
            Lint::new(config)?.check(&path, &text)
        } else {
            let paths = files(&cli.paths, &config)?;
            let lint = Lint::new(config)?;
            let mut found = Vec::new();
            for path in paths {
                found.extend(lint.check(&path, &read(&path)?));
            }
            found
        };
        findings.sort();
        Ok(findings)
    }
}

fn files(paths: &[PathBuf], config: &Config) -> AppError<Vec<PathBuf>> {
    let mut found = Vec::new();
    let Some((first, rest)) = paths.split_first() else {
        return Ok(found);
    };
    let mut walk = WalkBuilder::new(first);
    for path in rest {
        let _: &mut WalkBuilder = walk.add(path);
    }
    let walker = walk
        .hidden(false)
        .filter_entry(|entry| entry.file_name() != ".git")
        .overrides(globs(&config.include, &config.exclude)?)
        .build();
    for entry in walker {
        let entry = entry?;
        if entry.file_type().is_some_and(|kind| !kind.is_dir()) {
            found.push(entry.into_path());
        }
    }
    Ok(found)
}

fn read(path: &Path) -> AppError<String> {
    fs::read_to_string(path).map_err(|source| RunError::Read {
        path: path.to_path_buf(),
        source,
    })
}
