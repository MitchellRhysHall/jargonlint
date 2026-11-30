use crate::models::{FilePath, Hit};

#[derive(Debug, PartialEq, Eq)]
pub struct FileHits<'lint> {
    pub path: FilePath,
    pub hits: Vec<Hit<'lint>>,
}
