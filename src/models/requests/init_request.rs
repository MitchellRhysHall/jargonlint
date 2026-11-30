use std::path::PathBuf;

use clap::Args;

#[derive(Args, Debug)]
pub struct InitRequest {
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write this config file instead of jargonlint.toml"
    )]
    pub config: Option<PathBuf>,
}
