use serde::Deserialize;

use crate::models::{Pattern, Str};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextRules {
    pub apostrophe: char,
    pub ellipsis: char,
    pub escape: char,
    pub first_col: usize,
    pub first_line: usize,
    pub hide: Pattern,
    pub joiner: char,
    pub markup: Pattern,
    pub newline: char,
    pub sentence_ends: Str,
    pub starts: Pattern,
    pub word: Pattern,
}
