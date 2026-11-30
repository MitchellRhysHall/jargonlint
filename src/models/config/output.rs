use garde::Validate;
use serde::Deserialize;

use crate::models::Format;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Output {
    #[garde(range(min = 1))]
    pub cut_quotes_longer_than: usize,
    #[garde(skip)]
    pub format: Format,
}
