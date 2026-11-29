use crate::models::{Dictionary, Formulas, Num, ReadingLevel, Rules};

impl ReadingLevel {
    fn automated_readability(&self, rules: &Formulas) -> Num {
        &rules.ari_letters * (&self.letters / &self.words) + &rules.ari_words * &self.words
            - &rules.ari_offset
    }

    fn coleman_liau(&self, rules: &Formulas) -> Num {
        &rules.coleman_letters * (&rules.percent * (&self.letters / &self.words))
            - &rules.coleman_words * (&rules.percent / &self.words)
            - &rules.coleman_offset
    }

    fn flesch_kincaid(&self, rules: &Formulas) -> Num {
        &rules.kincaid_words * &self.words
            + &rules.kincaid_syllables * (&self.syllables / &self.words)
            - &rules.kincaid_offset
    }

    pub fn grades(sentence: &str, dictionary: &Dictionary, rules: &Rules) -> Vec<Num> {
        let level = dictionary.level(sentence, rules);
        let formulas = &rules.formulas;
        vec![
            level.flesch_kincaid(formulas),
            level.gunning_fog(formulas),
            level.smog(formulas),
            level.coleman_liau(formulas),
            level.automated_readability(formulas),
        ]
    }

    fn gunning_fog(&self, rules: &Formulas) -> Num {
        &rules.fog_weight * (&rules.percent * (&self.polysyllables / &self.words) + &self.words)
    }

    fn smog(&self, rules: &Formulas) -> Num {
        &rules.smog_weight * (&self.polysyllables * &rules.smog_sample).sqrt() + &rules.smog_offset
    }
}
