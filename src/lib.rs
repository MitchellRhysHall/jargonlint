mod controllers;
mod domain;
mod infra;
mod repos;
mod services;

pub use domain::enums::{Exit, Format};
pub use domain::errors::{AppError, Cause, RunError};
pub use domain::models::{
    Cli, Config, ConsoleRepo, FilePath, FileRepo, Finding, Globs, Lint, LintController,
    LintService, Log, Num, Prose, Readability, ReadingLevel, Sentence, Set,
};
pub use domain::rules::{
    FORMULAS, report, sentences, snippet, split_words, strip_inline, syllables,
};
