use serde::Deserialize;

use super::Num;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Readability {
    pub files: Vec<String>,
    pub grade: Num,
    pub threshold: usize,
}
