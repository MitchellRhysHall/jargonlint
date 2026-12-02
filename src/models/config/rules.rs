use garde::Validate;
use serde::Deserialize;

use crate::models::{FileRules, Formulas, Num, PruneRules, SyllableRules, SyntaxRules, TextRules};

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    #[garde(skip)]
    pub exit_failed: u8,
    #[garde(skip)]
    pub files: FileRules,
    #[garde(dive)]
    pub formulas: Formulas,
    #[garde(dive)]
    pub prune: PruneRules,
    #[garde(range(min = 1.0_f64))]
    pub rounding_scale: Num,
    #[garde(dive)]
    pub syllables: SyllableRules,
    #[garde(dive)]
    pub syntax: SyntaxRules,
    #[garde(dive)]
    pub text: TextRules,
}
