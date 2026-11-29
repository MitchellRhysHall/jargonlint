pub fn strip_inline(line: &str) -> String {
    let mut out = String::new();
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
    out.split_whitespace()
        .filter(|word| !word.contains("://"))
        .collect::<Vec<_>>()
        .join(" ")
}
