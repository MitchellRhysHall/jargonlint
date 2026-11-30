use garde::Validate;
use serde::Deserialize;

use crate::models::Num;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Formulas {
    #[garde(skip)]
    pub ari_letters: Num,
    #[garde(skip)]
    pub ari_offset: Num,
    #[garde(skip)]
    pub ari_words: Num,
    #[garde(skip)]
    pub coleman_letters: Num,
    #[garde(skip)]
    pub coleman_offset: Num,
    #[garde(skip)]
    pub coleman_words: Num,
    #[garde(skip)]
    pub fog_weight: Num,
    #[garde(skip)]
    pub kincaid_offset: Num,
    #[garde(skip)]
    pub kincaid_syllables: Num,
    #[garde(skip)]
    pub kincaid_words: Num,
    #[garde(skip)]
    pub percent: Num,
    #[garde(range(min = 1))]
    pub polysyllable: usize,
    #[garde(skip)]
    pub smog_offset: Num,
    #[garde(range(min = 0.0_f64))]
    pub smog_sample: Num,
    #[garde(skip)]
    pub smog_weight: Num,
}
