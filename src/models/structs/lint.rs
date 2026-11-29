use crate::models::{Dictionary, Prose, Rules, Set, Str};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static Dictionary,
    pub min_word_length: usize,
    pub prose: Option<Prose>,
    pub rules: Rules,
    pub snippet_chars: usize,
    pub symbols: Set<char>,
    pub words: Set<Str>,
}
