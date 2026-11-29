use crate::models::{AppError, FilePath, Globs, Report, Source};

#[derive(Debug)]
pub struct FileRepo;

impl FileRepo {
    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        path.read()
    }

    pub(crate) fn walk(globs: Globs, paths: &[FilePath]) -> AppError<Vec<FilePath>> {
        globs.walk(paths)
    }

    pub(crate) fn write(path: FilePath, report: &Report<'_>) -> AppError<()> {
        path.write(report)
    }
}
