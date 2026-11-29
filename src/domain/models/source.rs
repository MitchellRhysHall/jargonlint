use super::FilePath;

#[derive(Debug)]
pub struct Source {
    pub path: FilePath,
    pub text: String,
}
