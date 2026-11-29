use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyllableRules {
    pub before_le: char,
    pub keep_before: Vec<char>,
    pub least: usize,
    pub plural_ends: Vec<char>,
    pub silent: char,
    pub vowels: Vec<char>,
}
