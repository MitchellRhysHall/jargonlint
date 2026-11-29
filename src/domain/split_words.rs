use crate::models::{Str, StrBuf};

pub fn split_words(line: &str) -> Vec<(usize, Str)> {
    let mut found = Vec::new();
    let mut current = StrBuf::new();
    let mut start = 0;
    let mut prev: Option<char> = None;
    let mut chars = line.chars().enumerate().peekable();
    while let Some((col, ch)) = chars.next() {
        let next = chars.peek().map(|&(_, after)| after);
        if ch == '\\' && next.is_some_and(char::is_alphabetic) {
            take_word(&mut current, start, &mut found);
            let _: Option<(usize, char)> = chars.next();
            prev = None;
            continue;
        }
        let apostrophe = ch == '\''
            && prev.is_some_and(char::is_alphabetic)
            && next.is_some_and(char::is_alphabetic);
        if !ch.is_alphabetic() && !apostrophe {
            take_word(&mut current, start, &mut found);
            prev = None;
            continue;
        }
        let boundary = prev.is_some_and(|before| {
            (before.is_lowercase() && ch.is_uppercase())
                || (before.is_uppercase()
                    && ch.is_uppercase()
                    && next.is_some_and(char::is_lowercase))
        });
        if boundary {
            take_word(&mut current, start, &mut found);
        }
        if current.is_empty() {
            start = col + 1;
        }
        current.push(ch);
        prev = Some(ch);
    }
    take_word(&mut current, start, &mut found);
    found
}

fn take_word(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}
