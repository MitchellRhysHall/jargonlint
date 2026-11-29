use clap::Parser as _;

use crate::models::LintRequest;

impl LintRequest {
    pub fn from_env() -> Self {
        Self::parse()
    }
}
