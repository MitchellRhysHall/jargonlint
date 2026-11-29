use serde::Deserialize;

use super::{FileRules, Formulas, SyllableRules, TextRules};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub exit_failed: u8,
    pub files: FileRules,
    pub formulas: Formulas,
    pub precision: usize,
    pub syllables: SyllableRules,
    pub text: TextRules,
}
