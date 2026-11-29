use serde::Deserialize;

use super::{Format, Readability, Str};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub exclude: Vec<Str>,
    pub format: Format,
    pub include: Vec<Str>,
    pub min_word_length: usize,
    pub readability: Readability,
    pub snippet_chars: usize,
    pub symbols: Vec<char>,
    pub words: Vec<Str>,
}
