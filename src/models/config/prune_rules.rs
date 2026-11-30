use garde::Validate;
use serde::Deserialize;

use crate::models::Str;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct PruneRules {
    #[garde(skip)]
    pub comment_marks: Vec<Str>,
    #[garde(skip)]
    pub string_mark: char,
    #[garde(length(min = 1))]
    pub suffixes: Vec<Str>,
    #[garde(skip)]
    pub text_ends: Vec<Str>,
}
