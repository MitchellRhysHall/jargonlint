use crate::models::{AppError, FilePath, Report, Source};

#[derive(Debug)]
pub struct ConsoleRepo;

impl ConsoleRepo {
    pub(crate) fn read_stdin(path: FilePath) -> AppError<Source> {
        path.read_stdin()
    }

    pub(crate) fn stdout(report: &Report<'_>) -> AppError<()> {
        FilePath::from("-").write_stdout(report)
    }
}
