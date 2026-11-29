use crate::{AppError, ConsoleRepo, FilePath, Report, Source};

impl ConsoleRepo {
    pub(crate) fn read_stdin(path: FilePath) -> AppError<Source> {
        path.read_stdin()
    }

    pub(crate) fn stdout(report: &Report<'_>) -> AppError<()> {
        FilePath::from("-").write_stdout(report)
    }
}
