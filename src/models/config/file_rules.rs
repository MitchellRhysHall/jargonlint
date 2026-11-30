use serde::Deserialize;

use crate::models::Str;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRules {
    pub config: Str,
    pub skip_words_longer_than: Str,
    pub negate: char,
    pub paths: Vec<Str>,
    pub root: Str,
    pub skip: Str,
    pub stdin: Str,
    pub stdout: Str,
    pub words: Str,
}
