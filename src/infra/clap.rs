use clap::Parser as _;

use crate::Cli;

impl Cli {
    pub fn from_env() -> Self {
        Self::parse()
    }
}
