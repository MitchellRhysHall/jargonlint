use super::{Globs, Num};

#[derive(Debug)]
pub struct Prose {
    pub files: Globs,
    pub grade: Num,
    pub threshold: usize,
}
