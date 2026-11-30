use crate::models::{Dictionary, GradeRules, Rules, Set, Str};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static Dictionary,
    pub skip_words_shorter_than: usize,
    pub skip_words_longer_than: usize,
    pub grade_rules: Option<GradeRules>,
    pub rules: Rules,
    pub snippet_chars: usize,
    pub symbols: Set<char>,
    pub words: Set<Str>,
}
