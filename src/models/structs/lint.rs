use crate::models::{GradeRules, Rules, Set, Str, SyllableDictionary, Syntax, SyntaxParser};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static SyllableDictionary,
    pub skip_words_shorter_than: usize,
    pub skip_words_longer_than: usize,
    pub grade_rules: Option<GradeRules>,
    pub parsers: SyntaxParser,
    pub rules: Rules,
    pub cut_quotes_longer_than: usize,
    pub symbols: Set<char>,
    pub syntax: Syntax,
    pub words: Set<Str>,
}
