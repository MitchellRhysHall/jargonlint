use serde::Deserialize;

use crate::models::{FileRules, Formulas, Num, SyllableRules, TextRules};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub exit_failed: u8,
    pub files: FileRules,
    pub formulas: Formulas,
    pub scale: Num,
    pub syllables: SyllableRules,
    pub text: TextRules,
}
