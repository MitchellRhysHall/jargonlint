use garde::Validate;
use serde::Deserialize;

use crate::models::{Num, Str};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Readability {
    #[garde(range(min = 1, max = 5))]
    pub formulas_over_grade: usize,
    #[garde(skip)]
    pub include: Vec<Str>,
    #[garde(range(min = 1))]
    pub max_file_bytes: usize,
    #[garde(skip)]
    pub max_grade: Num,
    #[garde(skip)]
    pub max_negative_words: usize,
    #[garde(range(min = 1))]
    pub max_words: usize,
    #[garde(skip)]
    pub skip_sentences_shorter_than: usize,
}
