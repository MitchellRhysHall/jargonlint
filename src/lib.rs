mod controllers;
mod domain;
mod infra;
mod models;
mod repos;
mod services;

pub use controllers::LintController;
pub use domain::{FORMULAS, digits, sentences, snippet, split_words, strip_inline, syllables};
pub use models::{
    AppError, Cause, Cli, Config, Dictionary, Exit, FileFindings, FilePath, Finding, Format, Globs,
    Input, Lazy, Lint, Log, Num, Problem, Prose, Readability, ReadingLevel, Report, RunError,
    Sentence, Set, Source, Str, StrBuf,
};
pub use repos::{ConsoleRepo, FileRepo, SyllableRepo};
pub use services::LintService;
