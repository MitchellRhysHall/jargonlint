use garde::Validate;
use serde::Deserialize;

use crate::models::{Pattern, Str};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct TextRules {
    #[garde(skip)]
    pub ellipsis: char,
    #[garde(skip)]
    pub escape: char,
    #[garde(skip)]
    pub first_col: usize,
    #[garde(skip)]
    pub first_line: usize,
    #[garde(skip)]
    pub heading: Pattern,
    #[garde(skip)]
    pub hide: Vec<Pattern>,
    #[garde(skip)]
    pub indent: Str,
    #[garde(skip)]
    pub joiner: char,
    #[garde(skip)]
    pub markup: Vec<Pattern>,
    #[garde(skip)]
    pub newline: char,
    #[garde(skip)]
    pub negative_words: Pattern,
    #[garde(length(min = 1))]
    pub sentence_ends: Str,
    #[garde(skip)]
    pub starts: Pattern,
    #[garde(skip)]
    pub word: Pattern,
}
