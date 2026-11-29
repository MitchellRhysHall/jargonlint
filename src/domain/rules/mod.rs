mod globs;
mod lint;
mod reading_level;
mod report;
mod sentences;
mod snippet;
mod split_words;
mod strip_inline;
mod syllables;

pub use globs::globs;
pub use reading_level::{FORMULAS, ReadingLevel};
pub use report::report;
pub use sentences::sentences;
pub use snippet::snippet;
pub use split_words::split_words;
pub use strip_inline::strip_inline;
pub use syllables::syllables;
