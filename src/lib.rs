mod controllers;
mod domain;
mod services;

pub use domain::enums::Format;
pub use domain::errors::{AppError, RunError};
pub use domain::models::{
    Cli, Config, Finding, Lint, LintController, LintService, Prose, Readability, ReadingLevel,
    Sentence,
};
pub use domain::rules::{
    FORMULAS, globs, report, sentences, snippet, split_words, strip_inline, syllables,
};
