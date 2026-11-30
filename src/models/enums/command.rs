use clap::Subcommand;

use crate::models::PruneRequest;

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(
        about = "Count each allowed word, list them fewest first, and drop the rare ones from the config"
    )]
    Prune(PruneRequest),
}
