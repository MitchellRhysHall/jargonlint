use std::collections::HashSet;
use std::path::{Path, PathBuf};

use jargonlint::{
    Config, Finding, Format, Globs, Lint, Num, Prose, ReadingLevel, report, sentences, snippet,
    split_words, strip_inline, syllables,
};

#[test]
fn grades_match_hand_counts() {
    let [kincaid, fog, smog, coleman, ari] =
        ReadingLevel::grades("The service restarts when the config file changes.");
    assert_eq!(kincaid, Num::decimal(523, -2), "Flesch-Kincaid");
    assert_eq!(fog, Num::decimal(32, -1), "Gunning fog");
    assert_eq!(smog, Num::decimal(31291, -4), "SMOG");
    assert_eq!(coleman, Num::decimal(1137, -2), "Coleman-Liau");
    assert_eq!(ari, Num::decimal(72975, -4), "ARI");
}

#[test]
fn hard_sentences_fail_and_short_ones_are_skipped() {
    let lint = Lint {
        min_word_length: 100,
        prose: Globs::new(&["*.md".to_owned()], &[])
            .ok()
            .map(|files| Prose {
                files,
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
    assert_eq!(lines, vec![3], "only the long hard sentence fails");
}

#[test]
fn readability_grade_parse() {
    let grade = |value: &str| {
        toml::from_str::<Config>(&format!(
            "include = []\nwords = []\n[readability]\nfiles = []\ngrade = {value}\nthreshold = 3\n"
        ))
        .map(|config| config.readability.map(|readability| readability.grade))
        .ok()
    };
    assert_eq!(grade("9"), Some(Some(Num::from(9))), "whole grade");
    assert_eq!(
        grade("8.5"),
        Some(Some(Num::decimal(85, -1))),
        "float grade"
    );
    assert_eq!(grade("nan"), None, "nan grade fails");
}

#[test]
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
    assert_eq!(
        report(&findings, Format::Stylish),
        "a.md\n  1:2   error  first\n  10:3  error  second\n\nb.rs\n  4:1  error  third\n\n3 problems\n"
    );
    assert_eq!(
        report(&findings[2..], Format::Compact),
        "b.rs: line 4, col 1, Error - third\n"
    );
    assert_eq!(report(&findings[2..], Format::Unix), "b.rs:4:1: third\n");
    assert_eq!(report(&[], Format::Stylish), "");
}

#[test]
fn sentences_skip_code_tables_and_front_matter() {
    let markdown = "---\ntitle: x\n---\n# Heading\n\nOne two. Three\nfour!\n\n```\nnot prose.\n```\n| a | b |\nUse `cargo run` and [the docs](https://example.com).\n";
    let texts: Vec<(usize, String)> = sentences(markdown)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    assert_eq!(
        texts,
        vec![
            (4, "Heading".to_owned()),
            (6, "One two.".to_owned()),
            (6, "Three four!".to_owned()),
            (13, "Use and the docs.".to_owned()),
        ],
        "sentences and their first lines"
    );
}

#[test]
fn snippet_cuts_long_sentences() {
    let long = "word ".repeat(20);
    assert_eq!(
        snippet("Short one."),
        "Short one.",
        "short sentences stay whole"
    );
    assert!(
        snippet(&long).ends_with('\u{2026}'),
        "long sentences end with an ellipsis"
    );
}

#[test]
fn split_words_handles_case_and_apostrophes() {
    assert_eq!(
        split_words("parseHTTPServer don't snake_case \\nname"),
        vec![
            (1, "parse".to_owned()),
            (6, "http".to_owned()),
            (10, "server".to_owned()),
            (17, "don't".to_owned()),
            (23, "snake".to_owned()),
            (29, "case".to_owned()),
            (36, "name".to_owned()),
        ],
        "word splits with 1-based columns"
    );
}

#[test]
fn strip_inline_drops_code_and_links() {
    assert_eq!(
        strip_inline("Run `x` see [docs](a.md) at https://x.io **now**"),
        "Run see docs at now",
        "inline markup removed"
    );
}

#[test]
fn syllable_counts() {
    for (word, expected) in [
        ("the", 1),
        ("make", 1),
        ("table", 2),
        ("people", 2),
        ("service", 2),
        ("smile", 1),
        ("system", 2),
    ] {
        assert_eq!(syllables(word), expected, "syllables in {word}");
    }
}

#[test]
fn symbols_outside_list_are_reported() {
    let lint = Lint {
        min_word_length: 4,
        prose: None,
        symbols: HashSet::from(['\u{2026}', '\u{e9}']),
        words: HashSet::from(["caf\u{e9}".to_owned()]),
    };
    let found = lint.check(Path::new("a.md"), "caf\u{e9}\u{2026} na\u{ef}ve");
    let messages: Vec<String> = found.into_iter().map(|item| item.to_string()).collect();
    assert_eq!(
        messages,
        vec![
            "a.md:1:7: unknown word \"na\u{ef}ve\"".to_owned(),
            "a.md:1:9: symbol '\u{ef}' not allowed".to_owned()
        ],
        "unknown word and symbol, listed ones pass"
    );
}

#[test]
fn unknown_config_key_is_rejected() {
    let parsed = toml::from_str::<Config>("include = []\nwords = []\nwrods = []\n");
    assert!(
        parsed.is_err_and(|error| error.message().contains("unknown field")),
        "typo in key fails"
    );
}
