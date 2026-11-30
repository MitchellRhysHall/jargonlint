use clap::Args;

use crate::models::Num;

#[derive(Args, Debug)]
pub struct Overrides {
    #[arg(
        long,
        value_name = "GRADE",
        help = "Reading grade a sentence may reach"
    )]
    pub grade: Option<Num>,
    #[arg(long, value_name = "COUNT", help = "Skip sentences with fewer words")]
    pub min_words: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with fewer letters")]
    pub skip_words_shorter_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with more letters")]
    pub skip_words_longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Cut quoted sentences to this many characters"
    )]
    pub snippet_chars: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Formulas over the grade that make a hit"
    )]
    pub threshold: Option<usize>,
}
