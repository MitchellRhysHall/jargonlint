mod controllers;
mod domain;
mod infra;
mod repos;
mod services;

pub use domain::enums::{Exit, Format, Problem};
pub use domain::errors::{AppError, Cause, RunError};
pub use domain::models::{
    Cli, Config, ConsoleRepo, Dictionary, FileFindings, FilePath, FileRepo, Finding, Globs, Input,
    Lazy, Lint, LintController, LintService, Log, Num, Prose, Readability, ReadingLevel, Report,
    Sentence, Set, Source, SyllableRepo,
};
pub use domain::rules::{
    FORMULAS, digits, sentences, snippet, split_words, strip_inline, syllables,
};
