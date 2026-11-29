use crate::models::{Dictionary, Num, ReadingLevel};

impl ReadingLevel {
    pub const FORMULAS: usize = 5;

    fn automated_readability(&self) -> Num {
        Num::decimal(471, -2) * (&self.letters / &self.words) + Num::decimal(5, -1) * &self.words
            - Num::decimal(2143, -2)
    }

    fn coleman_liau(&self) -> Num {
        Num::decimal(588, -4) * (Num::from(100) * (&self.letters / &self.words))
            - Num::decimal(296, -3) * (Num::from(100) / &self.words)
            - Num::decimal(158, -1)
    }

    fn flesch_kincaid(&self) -> Num {
        Num::decimal(39, -2) * &self.words + Num::decimal(118, -1) * (&self.syllables / &self.words)
            - Num::decimal(1559, -2)
    }

    pub fn grades(sentence: &str, dictionary: &Dictionary) -> [Num; Self::FORMULAS] {
        let level = dictionary.level(sentence);
        [
            level.flesch_kincaid(),
            level.gunning_fog(),
            level.smog(),
            level.coleman_liau(),
            level.automated_readability(),
        ]
    }

    fn gunning_fog(&self) -> Num {
        Num::decimal(4, -1) * (Num::from(100) * (&self.polysyllables / &self.words) + &self.words)
    }

    fn smog(&self) -> Num {
        Num::decimal(1043, -3) * (&self.polysyllables * Num::from(30)).sqrt()
            + Num::decimal(31291, -4)
    }
}
