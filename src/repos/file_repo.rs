use crate::models::{AppError, FilePath, FileRules, Globs, Report, Source};

#[derive(Debug)]
pub struct FileRepo;

impl FileRepo {
    pub(crate) fn create(source: Source) -> AppError<FilePath> {
        source.path.create(&source.text)
    }

    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        path.read()
    }

    pub(crate) fn read_or_empty(path: FilePath) -> AppError<Source> {
        path.read_or_empty()
    }

    pub(crate) fn save(source: Source) -> AppError<()> {
        source.path.write(&source.text)
    }

    pub(crate) fn walk(
        exclude: Globs,
        include: &Globs,
        files: &FileRules,
        gitignore: bool,
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        exclude.walk(include, files, gitignore, paths)
    }

    pub(crate) fn write(path: FilePath, report: &Report<'_>) -> AppError<()> {
        path.write(report)
    }
}
