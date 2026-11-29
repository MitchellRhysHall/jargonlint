use crate::models::{Str, StrBuf};

const SNIPPET_CHARS: usize = 60;

pub fn snippet(sentence: &str) -> Str {
    let mut short = StrBuf::new();
    sentence
        .chars()
        .take(SNIPPET_CHARS)
        .for_each(|ch| short.push(ch));
    if sentence.chars().count() > SNIPPET_CHARS {
        short.push('\u{2026}');
    }
    short.take()
}
