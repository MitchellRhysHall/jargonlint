use serde::Deserialize;

use crate::models::Str;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextRules {
    pub apostrophe: char,
    pub ellipsis: char,
    pub escape: char,
    pub first_col: usize,
    pub first_line: usize,
    pub joiner: char,
    pub newline: char,
    pub sentence_ends: Str,
    pub url: Str,
}
