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
        spans("a.unknown", "{ not code }")?,
        elements_are![eq(&(SpanKind::Text, Str::from("{ not code }")))]
    )
}

#[cfg(feature = "lang-json")]
#[gtest]
fn json_names_and_values() -> Result<()> {
    verify_that!(
        spans("a.json", "{\"title\": \"some words\", \"count\": 1}")?,
        elements_are![
            eq(&(SpanKind::Name, Str::from("\"title\""))),
            eq(&(SpanKind::Quoted, Str::from("some words"))),
            eq(&(SpanKind::Name, Str::from("\"count\""))),
        ]
    )
}

#[cfg(feature = "lang-rust")]
#[gtest]
fn rust_names_each_name_and_drops_keywords() -> Result<()> {
    verify_that!(
        spans(
            "a.rs",
            "// first line\n// second line\nstruct Item { field: Kind }\nfn main(input: u8) {\n    let total = \"some text\";\n}\n"
        )?,
        elements_are![
            eq(&(
                SpanKind::Comment,
                Str::from("// first line\n// second line")
            )),
            eq(&(SpanKind::Name, Str::from("Item"))),
            eq(&(SpanKind::Name, Str::from("field"))),
            eq(&(SpanKind::Name, Str::from("Kind"))),
            eq(&(SpanKind::Name, Str::from("main"))),
            eq(&(SpanKind::Name, Str::from("input"))),
            eq(&(SpanKind::Name, Str::from("u8"))),
            eq(&(SpanKind::Name, Str::from("total"))),
            eq(&(SpanKind::Quoted, Str::from("some text"))),
        ]
    )
}
