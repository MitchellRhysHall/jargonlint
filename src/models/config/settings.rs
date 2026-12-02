use garde::Validate;
use serde::Deserialize;

use crate::models::{Files, Output, Readability, Rules, Symbols, Syntax, Words};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[garde(dive)]
    pub files: Files,
    #[garde(dive)]
    pub output: Output,
    #[garde(dive)]
    pub readability: Readability,
    #[garde(dive)]
    pub rules: Rules,
    #[garde(dive)]
    pub symbols: Symbols,
    #[garde(dive)]
    pub syntax: Syntax,
    #[garde(dive)]
    pub words: Words,
}
