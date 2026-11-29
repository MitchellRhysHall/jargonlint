use super::FilePath;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub path: FilePath,
    pub line: usize,
    pub col: usize,
    pub message: String,
}
