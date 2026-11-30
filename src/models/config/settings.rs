use garde::Validate;
use serde::Deserialize;

use crate::models::{Format, Readability, Rules, Str};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[garde(skip)]
    pub allowed_symbols: Vec<char>,
    #[garde(range(min = 1))]
    pub cut_quotes_longer_than: usize,
    #[garde(skip)]
    pub exclude: Vec<Str>,
    #[garde(skip)]
    pub format: Format,
    #[garde(skip)]
    pub include: Vec<Str>,
    #[garde(dive)]
    pub readability: Readability,
    #[garde(dive)]
    pub rules: Rules,
    #[garde(skip)]
    pub skip_gitignored: bool,
    #[garde(range(min = 1))]
    pub skip_words_longer_than: usize,
    #[garde(skip)]
    pub skip_words_shorter_than: usize,
    #[garde(skip)]
    pub words: Vec<Str>,
}
