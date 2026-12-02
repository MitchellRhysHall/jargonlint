use crate::models::{Dictionary, GradeRules, Grammars, Rules, Set, Str, Syntax};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static Dictionary,
    pub skip_words_shorter_than: usize,
    pub skip_words_longer_than: usize,
    pub grade_rules: Option<GradeRules>,
    pub grammars: Grammars,
    pub rules: Rules,
    pub cut_quotes_longer_than: usize,
    pub symbols: Set<char>,
    pub syntax: Syntax,
    pub words: Set<Str>,
}
