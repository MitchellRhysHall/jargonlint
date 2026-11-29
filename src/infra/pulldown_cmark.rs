use core::mem;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::models::{Paragraph, Str, StrBuf};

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
