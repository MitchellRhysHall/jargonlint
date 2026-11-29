use std::path::PathBuf;

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FilePath(pub PathBuf);
