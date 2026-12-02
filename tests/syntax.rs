use googletest::prelude::*;
use jargonlint::{Config, FilePath, Grammars, SettingsRepo, Source, SpanKind, Str};

fn spans(path: &str, text: &str) -> Result<Vec<(SpanKind, Str)>> {
    let (config, _) = Config::layered(
        SettingsRepo::defaults(),
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(""),
        },
    )
    .or_fail()?;
    Grammars::default()
        .spans(&FilePath::from(path), text, &config.rules.syntax)
        .into_iter()
        .map(|span| {
            Ok((
                span.kind,
                Str::from(text.get(span.start..span.end).or_fail()?),
            ))
        })
        .collect()
}

#[gtest]
fn a_file_with_no_parser_is_one_text_span() -> Result<()> {
    verify_that!(
        spans("notes.unknown", "{ not parsed }")?,
        elements_are![eq(&(SpanKind::Text, Str::from("{ not parsed }")))]
    )
}

#[cfg(feature = "lang-json")]
#[gtest]
fn json_keys_are_names_and_values_are_strings() -> Result<()> {
    verify_that!(
        spans("a.json", "{\"title\": \"hello wrold\", \"count\": 1}")?,
        elements_are![
            eq(&(SpanKind::Name, Str::from("\"title\""))),
            eq(&(SpanKind::Quoted, Str::from("\"hello wrold\""))),
            eq(&(SpanKind::Name, Str::from("\"count\""))),
        ]
    )
}

#[cfg(feature = "lang-rust")]
#[gtest]
fn rust_drops_keywords_and_local_names_and_joins_comment_lines() -> Result<()> {
    verify_that!(
        spans(
            "a.rs",
            "// first line\n// second line\nfn main() {\n    let total = \"some text\";\n}\n"
        )?,
        elements_are![
            eq(&(
                SpanKind::Comment,
                Str::from("// first line\n// second line")
            )),
            eq(&(SpanKind::Name, Str::from("main"))),
            eq(&(SpanKind::Quoted, Str::from("\"some text\""))),
        ]
    )
}
