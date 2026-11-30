use clap::Args;

use crate::models::Input;

#[derive(Args, Debug)]
pub struct PruneRequest {
    #[command(flatten)]
    pub input: Input,
    #[arg(
        long,
        value_name = "COUNT",
        default_value_t = usize::MIN,
        help = "Drop words used this many times or fewer"
    )]
    pub max_count: usize,
}
