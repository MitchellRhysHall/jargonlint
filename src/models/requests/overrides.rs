use clap::Args;

use crate::models::Num;

#[derive(Args, Debug)]
pub struct Overrides {
    #[arg(
        long,
        value_name = "COUNT",
        help = "Cut quoted sentences to this many characters"
    )]
    pub cut_quotes_longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Formulas over the grade that make a hit"
    )]
    pub formulas_over_grade: Option<usize>,
    #[arg(
        long,
        value_name = "GRADE",
        help = "Reading grade a sentence may reach"
    )]
    pub max_grade: Option<Num>,
    #[arg(long, value_name = "COUNT", help = "Skip sentences with fewer words")]
    pub skip_sentences_shorter_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with more letters")]
    pub skip_words_longer_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with fewer letters")]
    pub skip_words_shorter_than: Option<usize>,
}
