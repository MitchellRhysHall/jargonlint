use super::Globs;

#[derive(Debug)]
pub struct Prose {
    pub files: Globs,
    pub grade: f64,
    pub threshold: usize,
}
