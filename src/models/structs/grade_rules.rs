use crate::models::{Globs, Num};

#[derive(Debug)]
pub struct GradeRules {
    pub files: Globs,
    pub grade: Num,
    pub min_words: usize,
    pub threshold: usize,
}
