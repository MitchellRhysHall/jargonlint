use crate::{Finding, Format};

pub fn report(findings: &[Finding], format: Format) -> String {
    let mut lines = Vec::new();
    match format {
        Format::Compact => lines.extend(findings.iter().map(|found| {
            format!(
                "{}: line {}, col {}, Error - {}",
                found.path.display(),
                found.line,
                found.col,
                found.message
            )
        })),
        Format::Stylish => {
            for group in findings.chunk_by(|left, right| left.path == right.path) {
                let places: Vec<String> = group
                    .iter()
                    .map(|found| format!("{}:{}", found.line, found.col))
                    .collect();
                let width = places.iter().map(String::len).max().unwrap_or_default();
                if let Some(first) = group.first() {
                    lines.push(first.path.display().to_string());
                }
                for (place, found) in places.iter().zip(group) {
                    lines.push(format!("  {place:<width$}  error  {}", found.message));
                }
                lines.push(String::new());
            }
            if !findings.is_empty() {
                let noun = if findings.len() == 1 {
                    "problem"
                } else {
                    "problems"
                };
                lines.push(format!("{} {noun}", findings.len()));
            }
        }
        Format::Unix => lines.extend(findings.iter().map(ToString::to_string)),
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}
