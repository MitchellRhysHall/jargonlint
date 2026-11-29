use serde::Deserialize;

use super::Rules;

#[derive(Debug, Deserialize)]
pub(crate) struct Defaults {
    pub rules: Rules,
}
