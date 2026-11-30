use garde::Validate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Symbols {
    #[garde(skip)]
    pub allowed: Vec<char>,
}
