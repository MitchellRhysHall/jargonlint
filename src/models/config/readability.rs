use serde::Deserialize;

use crate::models::{Num, Str};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Readability {
    pub files: Vec<Str>,
    pub grade: Num,
    pub min_words: usize,
    pub threshold: usize,
}
