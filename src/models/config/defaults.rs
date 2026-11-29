use serde::Deserialize;

use crate::models::Rules;

#[derive(Debug, Deserialize)]
pub(crate) struct Defaults {
    pub rules: Rules,
}
