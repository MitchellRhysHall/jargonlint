use garde::Validate;
use serde::Deserialize;

use crate::models::SpanKind;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Syntax {
    #[garde(skip)]
    pub check: Vec<SpanKind>,
    #[garde(skip)]
    pub grade: Vec<SpanKind>,
}
