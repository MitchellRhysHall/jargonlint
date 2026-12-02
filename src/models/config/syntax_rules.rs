use std::collections::HashMap;

use garde::Validate;
use serde::Deserialize;

use crate::models::{SpanKind, Str};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct SyntaxRules {
    #[garde(skip)]
    pub captures: HashMap<Str, SpanKind>,
    #[garde(skip)]
    pub depth: usize,
    #[garde(skip)]
    pub files: HashMap<Str, Str>,
    #[garde(skip)]
    pub ignore: Vec<Str>,
    #[garde(skip)]
    pub shebang: Str,
    #[garde(skip)]
    pub split: char,
}
