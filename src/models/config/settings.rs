use garde::Validate;
use serde::Deserialize;

use crate::models::{Format, Readability, Rules, Str};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[garde(skip)]
    pub exclude: Vec<Str>,
    #[garde(skip)]
    pub format: Format,
    #[garde(skip)]
    pub gitignore: bool,
    #[garde(skip)]
    pub include: Vec<Str>,
    #[garde(skip)]
    pub skip_words_shorter_than: usize,
    #[garde(range(min = 1))]
    pub skip_words_longer_than: usize,
    #[garde(dive)]
    pub readability: Readability,
    #[garde(dive)]
    pub rules: Rules,
    #[garde(range(min = 1))]
    pub snippet_chars: usize,
    #[garde(skip)]
    pub symbols: Vec<char>,
    #[garde(skip)]
    pub words: Vec<Str>,
}
