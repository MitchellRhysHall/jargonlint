use core::fmt::Write as _;

use googletest::prelude::*;
use jargonlint::{
    Config, FileFindings, FilePath, Finding, Format, Globs, Lint, Num, Problem, Prose,
    ReadingLevel, Report, Sentence, Set, Str, StrBuf, SyllableRepo,
};

fn report(files: &[FileFindings<'_>], format: Format) -> Result<Str> {
    let mut text = StrBuf::new();
    write!(text, "{}", Report { files, format }).or_fail()?;
    Ok(text.take())
}

#[gtest]
fn grades_match_hand_counts() -> Result<()> {
    let [kincaid, fog, smog, coleman, ari] = ReadingLevel::grades(
        "The service restarts when the config file changes.",
        SyllableRepo::dictionary(),
    );
    verify_that!(kincaid, eq(&Num::decimal(523, -2)))?;
    verify_that!(fog, eq(&Num::decimal(32, -1)))?;
    verify_that!(smog, eq(&Num::decimal(31291, -4)))?;
    verify_that!(coleman, eq(&Num::decimal(1137, -2)))?;
    verify_that!(ari, eq(&Num::decimal(72975, -4)))
}

#[gtest]
fn hard_sentences_fail_and_short_ones_are_skipped() -> Result<()> {
    let lint = Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length: 100,
        prose: Some(Prose {
            files: Globs::new(&[Str::from("*.md")], &[]).or_fail()?,
            grade: Num::from(8),
            threshold: 3,
        }),
        symbols: Set::new(),
        words: Set::new(),
    };
    let text = "# Extraordinarily\n\nUnquestionably sophisticated institutional terminology overwhelms readers.\n";
    let lines: Vec<usize> = lint
        .check(FilePath::from("a.md"), text)
        .findings
        .into_iter()
        .map(|item| item.line)
        .collect();
    verify_that!(lines, eq(&vec![3]))
}

#[gtest]
fn readability_grade_parse() -> Result<()> {
    let grade = |value: &str| {
        let mut text = StrBuf::new();
        text.push_str("include = []\nwords = []\n[readability]\nfiles = []\ngrade = ");
        text.push_str(value);
        text.push_str("\nthreshold = 3\n");
        toml::from_str::<Config>(text.as_str())
            .map(|config| config.readability.map(|readability| readability.grade))
            .ok()
    };
    verify_that!(grade("9"), eq(&Some(Some(Num::from(9)))))?;
    verify_that!(grade("8.5"), eq(&Some(Some(Num::decimal(85, -1)))))?;
    verify_that!(grade("nan"), eq(&None))
}

#[gtest]
fn report_formats() -> Result<()> {
    let limit = Num::from(9);
    let files = [
        FileFindings {
            path: FilePath::from("a.md"),
            findings: vec![
                Finding {
                    line: 1,
                    col: 2,
                    problem: Problem::UnknownWord(Str::from("first")),
                },
                Finding {
                    line: 10,
                    col: 3,
                    problem: Problem::Symbol('\u{e9}'),
                },
            ],
        },
        FileFindings {
            path: FilePath::from("b.rs"),
            findings: vec![Finding {
                line: 4,
                col: 1,
                problem: Problem::Grade {
                    mean: Num::decimal(105, -1),
                    over: 4,
                    limit: &limit,
                    sentence: Str::from("Long one."),
                },
            }],
        },
    ];
    verify_that!(
        report(&files, Format::Stylish)?,
        eq(
            "a.md\n  1:2   error  unknown word \"first\"\n  10:3  error  symbol '\u{e9}' not allowed\n\nb.rs\n  4:1  error  grade 10.5 (4/5 formulas over 9): \"Long one.\"\n\n3 problems\n"
        )
    )?;
    verify_that!(
        report(&files[1..], Format::Compact)?,
        eq("b.rs: line 4, col 1, Error - grade 10.5 (4/5 formulas over 9): \"Long one.\"\n")
    )?;
    verify_that!(
        report(&files[..1], Format::Unix)?,
        eq("a.md:1:2: unknown word \"first\"\na.md:10:3: symbol '\u{e9}' not allowed\n")
    )?;
    verify_that!(report(&[], Format::Stylish)?, eq(""))
}

#[gtest]
fn sentences_skip_code_tables_and_front_matter() -> Result<()> {
    let markdown = "---\ntitle: x\n---\n# Heading\n\nOne two. Three\nfour!\n\n```\nnot prose.\n```\n| a | b |\n|---|---|\n| 1 | 2 |\n\nUse `cargo run` and [the docs](https://example.com).\n";
    let texts: Vec<(usize, Str)> = Sentence::parse(markdown)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    verify_that!(
        texts,
        eq(&vec![
            (4, Str::from("Heading")),
            (6, Str::from("One two.")),
            (6, Str::from("Three four!")),
            (16, Str::from("Use and the docs.")),
        ])
    )
}

#[gtest]
fn grade_findings_cut_long_sentences() -> Result<()> {
    let limit = Num::from(9);
    let mut long = StrBuf::new();
    (0..20).for_each(|_| long.push_str("word "));
    let mut expected = StrBuf::new();
    expected.push_str("a.md:1:1: grade 10.0 (5/5 formulas over 9): \"");
    (0..12).for_each(|_| expected.push_str("word "));
    expected.push_str("\u{2026}\"\n");
    let files = [FileFindings {
        path: FilePath::from("a.md"),
        findings: vec![Finding {
            line: 1,
            col: 1,
            problem: Problem::Grade {
                mean: Num::from(10),
                over: 5,
                limit: &limit,
                sentence: long.take(),
            },
        }],
    }];
    verify_that!(report(&files, Format::Unix)?, eq(expected.as_str()))
}

#[gtest]
fn split_words_handles_case_and_apostrophes() -> Result<()> {
    verify_that!(
        Str::words("parseHTTPServer don't snake_case \\nname"),
        eq(&vec![
            (1, Str::from("parse")),
            (6, Str::from("http")),
            (10, Str::from("server")),
            (17, Str::from("don't")),
            (23, Str::from("snake")),
            (29, Str::from("case")),
            (36, Str::from("name")),
        ])
    )
}

#[gtest]
fn sentences_drop_code_links_and_list_marks() -> Result<()> {
    let markdown = "Run `x` see [docs](a.md) at https://x.io **now**.\n\n1. First item here\n2. [ ] See ![a cat](cat.png) too\n\n<div>\nhidden.\n</div>\n";
    let texts: Vec<(usize, Str)> = Sentence::parse(markdown)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    verify_that!(
        texts,
        eq(&vec![
            (1, Str::from("Run see docs at now.")),
            (3, Str::from("First item here")),
            (4, Str::from("See a cat too")),
        ])
    )
}

#[gtest]
fn syllable_counts() -> Result<()> {
    let expected: [(&str, usize); 10] = [
        ("create", 2),
        ("Create", 2),
        ("jargonlint", 3),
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
        .map(|&(word, _)| (word, SyllableRepo::dictionary().syllables(word)))
        .collect();
    verify_that!(counts, eq(&expected))
}

#[gtest]
fn symbols_outside_list_are_reported() -> Result<()> {
    let lint = Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length: 4,
        prose: None,
        symbols: Set::from(['\u{2026}', '\u{e9}']),
        words: Set::from([Str::from("caf\u{e9}")]),
    };
    let found = lint.check(FilePath::from("a.md"), "caf\u{e9}\u{2026} na\u{ef}ve");
    verify_that!(
        report(&[found], Format::Unix)?,
        eq("a.md:1:7: unknown word \"na\u{ef}ve\"\na.md:1:9: symbol '\u{ef}' not allowed\n")
    )
}

#[gtest]
fn unknown_config_key_is_rejected() -> Result<()> {
    let error = toml::from_str::<Config>("include = []\nwords = []\nwrods = []\n")
        .err()
        .or_fail()?;
    verify_that!(error.message(), contains_substring("unknown field"))
}
