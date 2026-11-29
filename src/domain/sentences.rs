use super::strip_inline;
use crate::models::{Sentence, Str, StrBuf};

pub fn sentences(markdown: &str) -> Vec<Sentence> {
    let mut found = Vec::new();
    let mut paragraph: Vec<(usize, Str)> = Vec::new();
    let mut in_code = false;
    let mut in_front_matter = markdown.starts_with("---");
    for (index, raw) in markdown.lines().enumerate() {
        let line = raw.trim();
        if in_front_matter {
            in_front_matter = index == 0 || line != "---";
            continue;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            in_code = !in_code;
            split_paragraph(&mut paragraph, &mut found);
            continue;
        }
        let skipped = in_code
            || line.is_empty()
            || line.starts_with('|')
            || line.starts_with('<')
            || raw.starts_with("    ");
        let block_start = line.starts_with('#')
            || line.starts_with("- ")
            || line.starts_with("* ")
            || line.starts_with('>');
        if skipped || block_start {
            split_paragraph(&mut paragraph, &mut found);
        }
        if !skipped {
            let body = line.trim_start_matches(['#', '-', '*', '>', ' ']);
            paragraph.push((index + 1, strip_inline(body)));
        }
        if line.starts_with('#') {
            split_paragraph(&mut paragraph, &mut found);
        }
    }
    split_paragraph(&mut paragraph, &mut found);
    found
}

fn split_paragraph(paragraph: &mut Vec<(usize, Str)>, found: &mut Vec<Sentence>) {
    let mut current = StrBuf::new();
    let mut start = 0;
    for (line, text) in paragraph.drain(..) {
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
