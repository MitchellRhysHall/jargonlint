use serde::Deserialize;

use crate::models::Str;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRules {
    pub allowed: Str,
    pub config: Str,
    pub negate: char,
    pub paths: Vec<Str>,
    pub root: Str,
    pub skip: Str,
    pub stdin: Str,
    pub stdout: Str,
    pub words: Str,
}
