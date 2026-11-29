use core::mem;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::models::{Paragraph, Sentence, Str, StrBuf};

impl Paragraph {
    pub fn parse(markdown: &str) -> Vec<Self> {
        let breaks: Vec<usize> = markdown.match_indices('\n').map(|(at, _)| at).collect();
        let options = Options::ENABLE_TABLES
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
        let mut found = Vec::new();
        let mut lines: Vec<(usize, StrBuf)> = Vec::new();
        let mut hidden = 0_usize;
        let mut new_line = true;
        for (event, range) in Parser::new_ext(markdown, options).into_offset_iter() {
            if boundary(&event) {
                flush(&mut lines, &mut found);
                new_line = true;
            }
            if let Event::Start(tag) = &event
                && hides(tag)
            {
                hidden += 1;
            }
            if let Event::End(tag) = &event
                && ends_hidden(*tag)
            {
                hidden = hidden.saturating_sub(1);
            }
            if let Event::Text(text) = &event
                && hidden == 0
            {
                if new_line {
                    let line = breaks.partition_point(|&at| at < range.start) + 1;
                    lines.push((line, StrBuf::new()));
                    new_line = false;
                }
                if let Some((_, current)) = lines.last_mut() {
                    current.push_str(text);
                }
            }
            if matches!(event, Event::SoftBreak | Event::HardBreak) {
                new_line = true;
            }
        }
        flush(&mut lines, &mut found);
        found
    }
}

impl Sentence {
    pub fn parse(markdown: &str) -> Vec<Self> {
        let mut found = Vec::new();
        for paragraph in Paragraph::parse(markdown) {
            split_paragraph(paragraph, &mut found);
        }
        found
    }
}

const fn boundary(event: &Event<'_>) -> bool {
    matches!(
        event,
        Event::Start(Tag::Paragraph | Tag::Item | Tag::BlockQuote(_) | Tag::List(_))
            | Event::End(
                TagEnd::Paragraph
                    | TagEnd::Heading(_)
                    | TagEnd::Item
                    | TagEnd::BlockQuote(_)
                    | TagEnd::List(_)
            )
    )
}

const fn ends_hidden(tag: TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::CodeBlock | TagEnd::HtmlBlock | TagEnd::Table | TagEnd::MetadataBlock(_)
    )
}

fn flush(lines: &mut Vec<(usize, StrBuf)>, found: &mut Vec<Paragraph>) {
    if !lines.is_empty() {
        found.push(Paragraph(
            mem::take(lines)
                .into_iter()
                .map(|(line, text)| (line, prose(text.as_str())))
                .collect(),
        ));
    }
}

const fn hides(tag: &Tag<'_>) -> bool {
    matches!(
        tag,
        Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::Table(_) | Tag::MetadataBlock(_)
    )
}

fn prose(text: &str) -> Str {
    let mut out = StrBuf::new();
    for word in text.split_whitespace().filter(|word| !word.contains("://")) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out.take()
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
