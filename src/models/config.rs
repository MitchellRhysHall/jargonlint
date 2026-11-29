use serde::Deserialize;

use super::{Readability, Str};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub exclude: Vec<Str>,
    pub include: Vec<Str>,
    #[serde(default = "default_min_word_length")]
    pub min_word_length: usize,
    pub readability: Option<Readability>,
    #[serde(default)]
    pub symbols: Vec<char>,
    pub words: Vec<Str>,
}

const fn default_min_word_length() -> usize {
    4
}
