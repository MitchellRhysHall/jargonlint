use super::{Dictionary, Prose, Set};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static Dictionary,
    pub min_word_length: usize,
    pub prose: Option<Prose>,
    pub symbols: Set<char>,
    pub words: Set<String>,
}
