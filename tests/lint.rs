use std::collections::HashSet;
use std::path::{Path, PathBuf};

use googletest::prelude::*;
use jargonlint::{
    Config, Finding, Format, Globs, Lint, Num, Prose, ReadingLevel, report, sentences, snippet,
    split_words, strip_inline, syllables,
};

#[gtest]
fn grades_match_hand_counts() {
    let [kincaid, fog, smog, coleman, ari] =
        ReadingLevel::grades("The service restarts when the config file changes.");
    expect_eq!(kincaid, Num::decimal(523, -2));
    expect_eq!(fog, Num::decimal(32, -1));
    expect_eq!(smog, Num::decimal(31291, -4));
    expect_eq!(coleman, Num::decimal(1137, -2));
    expect_eq!(ari, Num::decimal(72975, -4));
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
        symbols: HashSet::new(),
        words: HashSet::new(),
    };
    let text = "# Extraordinarily\n\nUnquestionably sophisticated institutional terminology overwhelms readers.\n";
    let lines: Vec<usize> = lint
        .check(Path::new("a.md"), text)
        .into_iter()
        .map(|item| item.line)
        .collect();
    verify_eq!(lines, vec![3])
}

#[gtest]
fn readability_grade_parse() {
    let grade = |value: &str| {
        toml::from_str::<Config>(&format!(
            "include = []\nwords = []\n[readability]\nfiles = []\ngrade = {value}\nthreshold = 3\n"
        ))
        .map(|config| config.readability.map(|readability| readability.grade))
        .ok()
    };
    expect_eq!(grade("9"), Some(Some(Num::from(9))));
    expect_eq!(grade("8.5"), Some(Some(Num::decimal(85, -1))));
    expect_eq!(grade("nan"), None);
}

#[gtest]
fn report_formats() {
    let findings = [
        Finding {
            path: PathBuf::from("a.md"),
            line: 1,
            col: 2,
            message: "first".to_owned(),
        },
        Finding {
            path: PathBuf::from("a.md"),
            line: 10,
            col: 3,
            message: "second".to_owned(),
        },
        Finding {
            path: PathBuf::from("b.rs"),
            line: 4,
            col: 1,
            message: "third".to_owned(),
        },
    ];
    expect_eq!(
        report(&findings, Format::Stylish),
        "a.md\n  1:2   error  first\n  10:3  error  second\n\nb.rs\n  4:1  error  third\n\n3 problems\n"
    );
    expect_eq!(
        report(&findings[2..], Format::Compact),
        "b.rs: line 4, col 1, Error - third\n"
    );
    expect_eq!(report(&findings[2..], Format::Unix), "b.rs:4:1: third\n");
    expect_eq!(report(&[], Format::Stylish), "");
}

#[gtest]
fn sentences_skip_code_tables_and_front_matter() {
    let markdown = "---\ntitle: x\n---\n# Heading\n\nOne two. Three\nfour!\n\n```\nnot prose.\n```\n| a | b |\nUse `cargo run` and [the docs](https://example.com).\n";
    let texts: Vec<(usize, String)> = sentences(markdown)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    expect_eq!(
        texts,
        vec![
            (4, "Heading".to_owned()),
            (6, "One two.".to_owned()),
            (6, "Three four!".to_owned()),
            (13, "Use and the docs.".to_owned()),
        ]
    );
}

#[gtest]
fn snippet_cuts_long_sentences() {
    let long = "word ".repeat(20);
    expect_eq!(snippet("Short one."), "Short one.");
    expect_that!(snippet(&long), ends_with("\u{2026}"));
}

#[gtest]
fn split_words_handles_case_and_apostrophes() {
    expect_eq!(
        split_words("parseHTTPServer don't snake_case \\nname"),
        vec![
            (1, "parse".to_owned()),
            (6, "http".to_owned()),
            (10, "server".to_owned()),
            (17, "don't".to_owned()),
            (23, "snake".to_owned()),
            (29, "case".to_owned()),
            (36, "name".to_owned()),
        ]
    );
}

#[gtest]
fn strip_inline_drops_code_and_links() {
    expect_eq!(
        strip_inline("Run `x` see [docs](a.md) at https://x.io **now**"),
        "Run see docs at now"
    );
}

#[gtest]
fn syllable_counts() {
    let expected: [(&str, usize); 7] = [
        ("the", 1),
        ("make", 1),
        ("table", 2),
        ("people", 2),
        ("service", 2),
        ("smile", 1),
        ("system", 2),
    ];
    let counted: Vec<(&str, usize)> = expected
        .iter()
        .map(|&(word, _)| (word, syllables(word)))
        .collect();
    expect_eq!(counted, expected);
}

#[gtest]
fn symbols_outside_list_are_reported() {
    let lint = Lint {
        min_word_length: 4,
        prose: None,
        symbols: HashSet::from(['\u{2026}', '\u{e9}']),
        words: HashSet::from(["caf\u{e9}".to_owned()]),
    };
    let found = lint.check(Path::new("a.md"), "caf\u{e9}\u{2026} na\u{ef}ve");
    let messages: Vec<String> = found.into_iter().map(|item| item.to_string()).collect();
    expect_eq!(
        messages,
        vec![
            "a.md:1:7: unknown word \"na\u{ef}ve\"".to_owned(),
            "a.md:1:9: symbol '\u{ef}' not allowed".to_owned()
        ]
    );
}

#[gtest]
fn unknown_config_key_is_rejected() -> Result<()> {
    let error = toml::from_str::<Config>("include = []\nwords = []\nwrods = []\n")
        .err()
        .or_fail()?;
    verify_that!(error.message(), contains_substring("unknown field"))
}
