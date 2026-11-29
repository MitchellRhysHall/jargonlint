use crate::models::{Str, StrBuf};

pub fn strip_inline(line: &str) -> Str {
    let mut out = StrBuf::new();
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '`' {
            chars
                .by_ref()
                .take_while(|&inner| inner != '`')
                .for_each(drop);
        } else if ch == ']' && chars.peek() == Some(&'(') {
            chars
                .by_ref()
                .take_while(|&inner| inner != ')')
                .for_each(drop);
        } else if matches!(ch, '[' | '*') {
        } else {
            out.push(ch);
        }
    }
    let mut joined = StrBuf::new();
    for word in out
        .as_str()
        .split_whitespace()
        .filter(|word| !word.contains("://"))
    {
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(word);
    }
    joined.take()
}
