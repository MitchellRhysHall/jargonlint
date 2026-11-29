use serde::Deserialize;

use super::{Num, Str};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Readability {
    pub files: Vec<Str>,
    pub grade: Num,
    pub threshold: usize,
}
