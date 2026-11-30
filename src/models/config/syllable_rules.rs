use garde::Validate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct SyllableRules {
    #[garde(skip)]
    pub before_le: char,
    #[garde(skip)]
    pub keep_before: Vec<char>,
    #[garde(range(min = 1))]
    pub min_per_word: usize,
    #[garde(skip)]
    pub plural_ends: Vec<char>,
    #[garde(skip)]
    pub silent: char,
    #[garde(length(min = 1))]
    pub vowels: Vec<char>,
}
