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
    pub split: char,
}
