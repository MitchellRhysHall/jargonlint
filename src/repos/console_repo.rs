use std::io::{self, Read as _};

use crate::{AppError, Cause, ConsoleRepo, FilePath, RunError};

impl ConsoleRepo {
    pub(crate) fn read_stdin(path: &FilePath) -> AppError<String> {
        let mut text = String::new();
        let _: usize = io::stdin()
            .read_to_string(&mut text)
            .map_err(|source| RunError::Read {
                path: path.clone(),
                source: Cause(Box::new(source)),
            })?;
        Ok(text)
    }

    pub(crate) fn stderr(line: &str) {
        eprintln!("{line}");
    }

    pub(crate) fn stdout(text: &str) {
        print!("{text}");
    }
}
