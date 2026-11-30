use clap::Args;

use crate::models::Input;

#[derive(Args, Debug)]
pub struct PruneRequest {
    #[command(flatten)]
    pub input: Input,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Drop words used this many times or fewer (0 if no other filter)"
    )]
    pub max_count: Option<usize>,
    #[arg(
        long,
        value_name = "LENGTH",
        help = "Drop words with more characters than this"
    )]
    pub longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Drop words with more syllables than this"
    )]
    pub more_syllables_than: Option<usize>,
}
