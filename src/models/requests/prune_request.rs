use clap::Args;

use crate::models::{Format, Input, PruneFilter};

#[derive(Args, Debug)]
pub struct PruneRequest {
    #[command(flatten)]
    pub input: Input,
    #[command(flatten)]
    pub filter: PruneFilter,
    #[arg(short, long, value_enum, help = "Output format for --places")]
    pub format: Option<Format>,
    #[arg(long, help = "List each place where a word to drop is used")]
    pub places: bool,
}
