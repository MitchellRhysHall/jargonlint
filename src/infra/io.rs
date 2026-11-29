use std::fs;
use std::io::{self, Read as _};
use std::path::Path;

use crate::{AppError, Io, RunError};

impl Io {
    pub(crate) fn read(path: &Path) -> AppError<String> {
        fs::read_to_string(path).map_err(|source| RunError::Read {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }

    pub(crate) fn read_stdin(path: &Path) -> AppError<String> {
        let mut text = String::new();
        let _: usize = io::stdin()
            .read_to_string(&mut text)
            .map_err(|source| RunError::Read {
                path: path.to_path_buf(),
                source: Box::new(source),
            })?;
        Ok(text)
    }

    pub(crate) fn stderr(line: &str) {
        eprintln!("{line}");
    }

    pub(crate) fn stdout(text: &str) {
        print!("{text}");
    }

    pub(crate) fn write(path: &Path, text: &str) -> AppError<()> {
        fs::write(path, text).map_err(|source| RunError::Write {
            path: path.to_path_buf(),
            source: Box::new(source),
        })
    }
}
