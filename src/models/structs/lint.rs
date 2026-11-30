use crate::models::{Dictionary, GradeRules, Rules, Set, Str};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static Dictionary,
    pub min_word_length: usize,
    pub max_word_length: Option<usize>,
    pub grade_rules: Option<GradeRules>,
    pub rules: Rules,
    pub snippet_chars: usize,
    pub symbols: Set<char>,
    pub words: Set<Str>,
}
