use std::collections::HashSet;

use super::Prose;

#[derive(Debug)]
pub struct Lint {
    pub min_word_length: usize,
    pub prose: Option<Prose>,
    pub symbols: HashSet<char>,
    pub words: HashSet<String>,
}
