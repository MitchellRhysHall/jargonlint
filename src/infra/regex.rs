use core::mem;
use core::num::NonZeroUsize;

use regex::{Captures, Regex};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::models::{Paragraph, Pattern, Sentence, Str, StrBuf, TextRules};

impl Paragraph {
    pub fn parse(text: &str, rules: &TextRules) -> Vec<Self> {
        let visible = strip_all(&rules.hide, text, rules);
        let mut found = Vec::new();
        let mut lines: Vec<(usize, Str)> = Vec::new();
        for (line, number) in visible.split(rules.newline).zip(rules.first_line..) {
            let heading = rules.heading.is_match(line);
            if heading || line.trim().is_empty() || rules.starts.is_match(line) {
                flush(&mut lines, &mut found, rules);
            }
            let plain = strip_all(&rules.markup, line, rules);
            if !plain.trim().is_empty() {
                lines.push((number, plain));
            }
            if heading {
                flush(&mut lines, &mut found, rules);
            }
        }
        flush(&mut lines, &mut found, rules);
        found
    }
}

impl Pattern {
    pub fn find_iter<'text>(&self, text: &'text str) -> impl Iterator<Item = (usize, &'text str)> {
        self.0
            .find_iter(text)
            .map(|found| (found.start(), found.as_str()))
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }

    pub fn strip(&self, text: &str, rules: &TextRules) -> Str {
        let kept = self.0.replace_all(text, |found: &Captures<'_>| -> String {
            let mut out: String = found
                .iter()
                .skip(NonZeroUsize::MIN.get())
                .flatten()
                .map(|group| group.as_str())
                .collect();
            let lines = found.get(usize::MIN).map_or(usize::MIN, |whole| {
                whole.as_str().matches(rules.newline).count()
            });
            let kept_lines = out.matches(rules.newline).count();
            (kept_lines..lines).for_each(|_| out.push(rules.newline));
            out
        });
        Str::from(kept.as_ref())
    }
}

impl<'de> Deserialize<'de> for Pattern {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let text = Str::deserialize(deserializer)?;
        Regex::new(&text).map(Self).map_err(De::Error::custom)
    }
}

impl Sentence {
    pub fn parse(text: &str, rules: &TextRules) -> Vec<Self> {
        let mut found = Vec::new();
        for paragraph in Paragraph::parse(text, rules) {
            split_paragraph(paragraph, &mut found, rules);
        }
        found
    }
}

fn flush(lines: &mut Vec<(usize, Str)>, found: &mut Vec<Paragraph>, rules: &TextRules) {
    if !lines.is_empty() {
        found.push(Paragraph(
            mem::take(lines)
                .into_iter()
                .map(|(line, text)| (line, prose(&text, rules)))
                .collect(),
        ));
    }
}

fn prose(text: &str, rules: &TextRules) -> Str {
    let mut out = StrBuf::new();
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(rules.joiner);
        }
        out.push_str(word);
    }
    out.take()
}

fn split_paragraph(paragraph: Paragraph, found: &mut Vec<Sentence>, rules: &TextRules) {
    let mut current = StrBuf::new();
    let mut start = usize::MIN;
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
            if rules.sentence_ends.contains(ch)
                && chars.peek().is_none_or(|next| next.is_whitespace())
            {
                found.push(Sentence {
                    line: start,
                    text: Str::from(current.as_str().trim()),
                });
                current.clear();
            }
        }
        if !current.is_empty() {
            current.push(rules.joiner);
        }
    }
    if current.as_str().chars().any(char::is_alphabetic) {
        found.push(Sentence {
            line: start,
            text: Str::from(current.as_str().trim()),
        });
    }
}

fn strip_all(patterns: &[Pattern], text: &str, rules: &TextRules) -> Str {
    patterns
        .iter()
        .fold(Str::from(text), |kept, pattern| pattern.strip(&kept, rules))
}
