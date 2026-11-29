use super::Str;

#[derive(Debug, PartialEq, Eq)]
pub struct Sentence {
    pub line: usize,
    pub text: Str,
}
