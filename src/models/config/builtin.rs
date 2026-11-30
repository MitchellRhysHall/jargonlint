use serde::Deserialize;

use crate::models::FileRules;

#[derive(Debug, Deserialize)]
pub struct Builtin {
    pub exit_failed: u8,
    pub files: FileRules,
}
