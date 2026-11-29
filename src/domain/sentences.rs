use crate::models::{Paragraph, Sentence, Str, StrBuf};

pub fn sentences(markdown: &str) -> Vec<Sentence> {
    let mut found = Vec::new();
    for paragraph in Paragraph::parse(markdown) {
        split_paragraph(paragraph, &mut found);
    }
    found
}

fn split_paragraph(paragraph: Paragraph, found: &mut Vec<Sentence>) {
    let mut current = StrBuf::new();
    let mut start = 0;
    for (line, text) in paragraph.0 {
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if current.is_empty() {
                if ch.is_whitespace() {
                    continue;
                }
                start = line;
            }
            current.push(ch);
            if matches!(ch, '.' | '!' | '?') && chars.peek().is_none_or(|next| next.is_whitespace())
            {
                found.push(Sentence {
                    line: start,
                    text: Str::from(current.as_str().trim()),
                });
                current.clear();
            }
        }
        current.push(' ');
    }
    if current.as_str().chars().any(char::is_alphabetic) {
        found.push(Sentence {
            line: start,
            text: Str::from(current.as_str().trim()),
        });
    }
}
