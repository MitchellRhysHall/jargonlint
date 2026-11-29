use crate::{AppError, ConsoleRepo, FilePath};

impl ConsoleRepo {
    pub(crate) fn read_stdin(path: &FilePath) -> AppError<String> {
        path.read_stdin()
    }

    pub(crate) fn stdout(text: &str) -> AppError<()> {
        FilePath::from("-").write_stdout(text)
    }
}
