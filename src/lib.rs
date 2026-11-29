mod controllers;
mod domain;
mod infra;
mod services;

pub use domain::enums::Format;
pub use domain::errors::{AppError, RunError};
pub use domain::models::{
    Cli, Config, Finding, Globs, Io, Lint, LintController, LintService, Num, Prose, Readability,
    ReadingLevel, Sentence,
};
pub use domain::rules::{
    FORMULAS, report, sentences, snippet, split_words, strip_inline, syllables,
};
