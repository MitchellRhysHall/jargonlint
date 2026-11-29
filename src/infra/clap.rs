use clap::Parser as _;

use crate::models::Cli;

impl Cli {
    pub fn from_env() -> Self {
        Self::parse()
    }
}
