use garde::Validate;
use serde::Deserialize;

use crate::models::Str;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Files {
    #[garde(skip)]
    pub exclude: Vec<Str>,
    #[garde(skip)]
    pub include: Vec<Str>,
    #[garde(skip)]
    pub skip_gitignored: bool,
    #[garde(range(min = 1))]
    pub skip_larger_than_bytes: u64,
    #[garde(range(min = 1))]
    pub skip_smaller_than_bytes: u64,
}
