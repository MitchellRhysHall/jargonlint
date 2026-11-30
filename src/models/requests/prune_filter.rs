use clap::Args;

use crate::models::Str;

#[derive(Args, Debug, Default)]
pub struct PruneFilter {
    #[arg(
        long,
        value_name = "COUNT",
        help = "Drop words used this many times or fewer (0 if no other filter)"
    )]
    pub max_count: Option<usize>,
    #[arg(
        long,
        help = "Drop only words with a base form on the list, as in exits for exit"
    )]
    pub has_base: bool,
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
        long = "only-in",
        value_name = "GLOB",
        help = "Drop only words used in files matching this glob and no other files; may repeat"
    )]
    pub only_in: Vec<Str>,
    #[arg(
        long,
        help = "Drop only words used as text (markdown, string or comment), not as a name in code"
    )]
    pub only_text: bool,
    #[arg(
        long = "word",
        value_name = "WORD",
        help = "Drop only this word; may repeat"
    )]
    pub words: Vec<Str>,
}
