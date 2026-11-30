use garde::Validate;
use serde::Deserialize;

use crate::models::Str;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Words {
    #[garde(skip)]
    pub allowed: Vec<Str>,
    #[garde(range(min = 1))]
    pub skip_longer_than: usize,
    #[garde(skip)]
    pub skip_shorter_than: usize,
}
