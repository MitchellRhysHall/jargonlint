use crate::{AppError, FilePath, FileRepo, Globs};

impl FileRepo {
    pub(crate) fn read(path: &FilePath) -> AppError<String> {
        path.read()
    }

    pub(crate) fn walk(globs: &Globs, paths: &[FilePath]) -> AppError<Vec<FilePath>> {
        globs.walk(paths)
    }

    pub(crate) fn write(path: &FilePath, text: &str) -> AppError<()> {
        path.write(text)
    }
}
