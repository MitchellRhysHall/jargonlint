use serde::Deserialize;

use super::Readability;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub exclude: Vec<String>,
    pub include: Vec<String>,
    #[serde(default = "default_min_word_length")]
    pub min_word_length: usize,
    pub readability: Option<Readability>,
    #[serde(default)]
    pub symbols: Vec<char>,
    pub words: Vec<String>,
}

const fn default_min_word_length() -> usize {
    4
}
