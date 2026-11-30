use clap::Subcommand;

use crate::models::{InitRequest, PruneRequest};

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(about = "Write a new config whose words list holds the base words")]
    Init(InitRequest),
    #[command(
        about = "Count each allowed word, list them fewest first, and drop the rare ones from the config"
    )]
    Prune(PruneRequest),
}
