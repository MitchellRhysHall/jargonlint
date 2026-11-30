use garde::Validate;
use serde::Deserialize;

use crate::models::{Num, Str};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Readability {
    #[garde(skip)]
    pub files: Vec<Str>,
    #[garde(skip)]
    pub grade: Num,
    #[garde(skip)]
    pub min_words: usize,
    #[garde(range(min = 1, max = 5))]
    pub threshold: usize,
}
