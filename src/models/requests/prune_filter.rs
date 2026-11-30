use clap::Args;

use crate::models::Str;

#[derive(Args, Debug)]
pub struct PruneFilter {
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
    #[arg(
        long = "word",
        value_name = "WORD",
        help = "Drop only this word; may repeat"
    )]
    pub words: Vec<Str>,
}
