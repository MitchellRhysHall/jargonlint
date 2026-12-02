use core::any;
use core::cmp::Reverse;
use core::fmt::{self, Debug, Formatter};

use arborium::GrammarStore;
use arborium::advanced::ParseContext;

use crate::models::{FilePath, Grammars, Span, SpanKind, SyntaxRules};

impl Grammars {
    fn paint(
        &self,
        path: &FilePath,
        text: &str,
        rules: &SyntaxRules,
    ) -> Option<Vec<Option<SpanKind>>> {
        let language = arborium::detect_language(path.0.file_name()?.to_str()?)?;
        let grammar = self.0.get(language)?;
        let mut context = ParseContext::for_grammar(&grammar).ok()?;
        let parsed = grammar.parse(&mut context, text).spans;
        if parsed.is_empty() {
            return None;
        }
        let mut found: Vec<(usize, usize, u32, SpanKind)> = parsed
            .into_iter()
            .filter_map(|span| {
                let kind = capture_kind(&span.capture, rules)?;
                let start = usize::try_from(span.start).ok()?;
                let end = usize::try_from(span.end).ok()?;
                Some((start, end, span.pattern_index, kind))
            })
            .collect();
        found.sort_by_key(|&(start, end, pattern, _)| (start, Reverse(end), Reverse(pattern)));
        let mut painted = vec![None; text.len()];
        for (start, end, _, kind) in found {
            if let Some(bytes) = painted.get_mut(start..end) {
                bytes.fill(Some(kind));
            }
        }
        Some(painted)
    }

    pub fn spans(&self, path: &FilePath, text: &str, rules: &SyntaxRules) -> Vec<Span> {
        let Some(painted) = self.paint(path, text, rules) else {
            return vec![Span {
                start: usize::MIN,
                end: text.len(),
                kind: SpanKind::Text,
            }];
        };
        let mut spans: Vec<Span> = Vec::new();
        let mut at = usize::MIN;
        for run in painted.chunk_by(|left, right| left == right) {
            let (start, end) = (at, at + run.len());
            at = end;
            let Some(&Some(kind)) = run.first() else {
                continue;
            };
            match spans.last_mut() {
                Some(last)
                    if last.kind == kind
                        && text
                            .get(last.end..start)
                            .is_some_and(|gap| gap.trim().is_empty()) =>
                {
                    last.end = end;
                }
                _ => spans.push(Span { start, end, kind }),
            }
        }
        spans
    }
}

impl Debug for Grammars {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct(any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}

impl Default for Grammars {
    fn default() -> Self {
        Self(GrammarStore::new())
    }
}

fn capture_kind(capture: &str, rules: &SyntaxRules) -> Option<SpanKind> {
    let mut name = capture;
    loop {
        if let Some(&kind) = rules.captures.get(name) {
            return Some(kind);
        }
        name = name.rsplit_once(rules.split)?.0;
    }
}
