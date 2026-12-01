use crate::models::FilePath;

#[derive(Debug)]
pub struct FileList<'run>(pub &'run [FilePath]);
