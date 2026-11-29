use super::{Prose, Set};

#[derive(Debug)]
pub struct Lint {
    pub min_word_length: usize,
    pub prose: Option<Prose>,
    pub symbols: Set<char>,
    pub words: Set<String>,
}
