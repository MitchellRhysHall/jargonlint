use googletest::prelude::*;
use jargonlint::{
    Config, FilePath, Finding, Format, Globs, Lint, Num, Prose, ReadingLevel, Set, report,
    sentences, snippet, split_words, strip_inline, syllables,
};

#[gtest]
fn grades_match_hand_counts() -> Result<()> {
    let [kincaid, fog, smog, coleman, ari] =
        ReadingLevel::grades("The service restarts when the config file changes.");
    verify_that!(kincaid, eq(&Num::decimal(523, -2)))?;
    verify_that!(fog, eq(&Num::decimal(32, -1)))?;
    verify_that!(smog, eq(&Num::decimal(31291, -4)))?;
    verify_that!(coleman, eq(&Num::decimal(1137, -2)))?;
    verify_that!(ari, eq(&Num::decimal(72975, -4)))
}

#[gtest]
fn hard_sentences_fail_and_short_ones_are_skipped() -> Result<()> {
    let lint = Lint {
        min_word_length: 100,
        prose: Some(Prose {
            files: Globs::new(&["*.md".to_owned()], &[]).or_fail()?,
            grade: Num::from(8),
            threshold: 3,
        }),
        symbols: Set::new(),
        words: Set::new(),
    };
    let text = "# Extraordinarily\n\nUnquestionably sophisticated institutional terminology overwhelms readers.\n";
    let lines: Vec<usize> = lint
        .check(&FilePath::from("a.md"), text)
        .into_iter()
        .map(|item| item.line)
        .collect();
    verify_that!(lines, eq(&vec![3]))
}

#[gtest]
fn readability_grade_parse() -> Result<()> {
    let grade = |value: &str| {
        toml::from_str::<Config>(&format!(
            "include = []\nwords = []\n[readability]\nfiles = []\ngrade = {value}\nthreshold = 3\n"
        ))
        .map(|config| config.readability.map(|readability| readability.grade))
        .ok()
    };
    verify_that!(grade("9"), eq(&Some(Some(Num::from(9)))))?;
    verify_that!(grade("8.5"), eq(&Some(Some(Num::decimal(85, -1)))))?;
    verify_that!(grade("nan"), eq(&None))
}

#[gtest]
fn report_formats() -> Result<()> {
    let findings = [
        Finding {
            path: FilePath::from("a.md"),
            line: 1,
            col: 2,
            message: "first".to_owned(),
        },
        Finding {
            path: FilePath::from("a.md"),
            line: 10,
            col: 3,
            message: "second".to_owned(),
        },
        Finding {
            path: FilePath::from("b.rs"),
            line: 4,
            col: 1,
            message: "third".to_owned(),
        },
    ];
    verify_that!(
        report(&findings, Format::Stylish),
        eq(
            "a.md\n  1:2   error  first\n  10:3  error  second\n\nb.rs\n  4:1  error  third\n\n3 problems\n"
        )
    )?;
    verify_that!(
        report(&findings[2..], Format::Compact),
        eq("b.rs: line 4, col 1, Error - third\n")
    )?;
    verify_that!(
        report(&findings[2..], Format::Unix),
        eq("b.rs:4:1: third\n")
    )?;
    verify_that!(report(&[], Format::Stylish), eq(""))
}

#[gtest]
fn sentences_skip_code_tables_and_front_matter() -> Result<()> {
    let markdown = "---\ntitle: x\n---\n# Heading\n\nOne two. Three\nfour!\n\n```\nnot prose.\n```\n| a | b |\nUse `cargo run` and [the docs](https://example.com).\n";
    let texts: Vec<(usize, String)> = sentences(markdown)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    verify_that!(
        texts,
        eq(&vec![
            (4, "Heading".to_owned()),
            (6, "One two.".to_owned()),
            (6, "Three four!".to_owned()),
            (13, "Use and the docs.".to_owned()),
        ])
    )
}

#[gtest]
fn snippet_cuts_long_sentences() -> Result<()> {
    let long = "word ".repeat(20);
    verify_that!(snippet("Short one."), eq("Short one."))?;
    verify_that!(snippet(&long), ends_with("\u{2026}"))
}

#[gtest]
fn split_words_handles_case_and_apostrophes() -> Result<()> {
    verify_that!(
        split_words("parseHTTPServer don't snake_case \\nname"),
        eq(&vec![
            (1, "parse".to_owned()),
            (6, "http".to_owned()),
            (10, "server".to_owned()),
            (17, "don't".to_owned()),
            (23, "snake".to_owned()),
            (29, "case".to_owned()),
            (36, "name".to_owned()),
        ])
    )
}

#[gtest]
fn strip_inline_drops_code_and_links() -> Result<()> {
    verify_that!(
        strip_inline("Run `x` see [docs](a.md) at https://x.io **now**"),
        eq("Run see docs at now")
    )
}

#[gtest]
fn syllable_counts() -> Result<()> {
    let expected: [(&str, usize); 7] = [
        ("the", 1),
        ("make", 1),
        ("table", 2),
        ("people", 2),
        ("service", 2),
        ("smile", 1),
        ("system", 2),
    ];
    let counts: Vec<(&str, usize)> = expected
        .iter()
        .map(|&(word, _)| (word, syllables(word)))
        .collect();
    verify_that!(counts, eq(&expected))
}

#[gtest]
fn symbols_outside_list_are_reported() -> Result<()> {
    let lint = Lint {
        min_word_length: 4,
        prose: None,
        symbols: Set::from(['\u{2026}', '\u{e9}']),
        words: Set::from(["caf\u{e9}".to_owned()]),
    };
    let found = lint.check(&FilePath::from("a.md"), "caf\u{e9}\u{2026} na\u{ef}ve");
    let messages: Vec<String> = found.into_iter().map(|item| item.to_string()).collect();
    verify_that!(
        messages,
        eq(&vec![
            "a.md:1:7: unknown word \"na\u{ef}ve\"".to_owned(),
            "a.md:1:9: symbol '\u{ef}' not allowed".to_owned()
        ])
    )
}

#[gtest]
fn unknown_config_key_is_rejected() -> Result<()> {
    let error = toml::from_str::<Config>("include = []\nwords = []\nwrods = []\n")
        .err()
        .or_fail()?;
    verify_that!(error.message(), contains_substring("unknown field"))
}
