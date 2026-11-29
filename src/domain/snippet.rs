const SNIPPET_CHARS: usize = 60;

pub fn snippet(sentence: &str) -> String {
    let mut short: String = sentence.chars().take(SNIPPET_CHARS).collect();
    if sentence.chars().count() > SNIPPET_CHARS {
        short.push('\u{2026}');
    }
    short
}
