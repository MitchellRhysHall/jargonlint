use crate::models::{Formulas, Num, ReadingLevel, Rules, SyllableDictionary, SyllableRules};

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

    pub fn grades(sentence: &str, dictionary: &SyllableDictionary, rules: &Rules) -> Vec<Num> {
        let level = dictionary.level(sentence, rules, estimate);
        let formulas = &rules.formulas;
        [
            level.flesch_kincaid(formulas),
            level.gunning_fog(formulas),
            level.smog(formulas),
            level.coleman_liau(formulas),
            level.automated_readability(formulas),
        ]
        .iter()
        .map(|grade| grade.round(&rules.rounding_scale))
        .collect()
    }

    fn gunning_fog(&self, rules: &Formulas) -> Num {
        &rules.fog_weight * (&rules.percent * (&self.polysyllables / &self.words) + &self.words)
    }

    fn smog(&self, rules: &Formulas) -> Num {
        &rules.smog_weight * (&self.polysyllables * &rules.smog_sample).sqrt() + &rules.smog_offset
    }

    pub fn syllables(word: &str, dictionary: &SyllableDictionary, rules: &SyllableRules) -> usize {
        dictionary.syllables(word, rules, estimate)
    }
}

fn estimate(word: &str, rules: &SyllableRules) -> usize {
    let letters: Vec<char> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    let vowel = |letter: &char| rules.vowels.contains(letter);
    let mut count = letters
        .iter()
        .scan(false, |prev, letter| {
            let starts = vowel(letter) && !*prev;
            *prev = vowel(letter);
            Some(starts)
        })
        .filter(|starts| *starts)
        .count();
    count -= usize::from(letters.last() == Some(&rules.silent) && count > rules.min_per_word);
    if let [.., before, middle, last] = letters.as_slice() {
        count -= usize::from(
            *middle == rules.silent
                && rules.plural_ends.contains(last)
                && !vowel(before)
                && !rules.keep_before.contains(before)
                && count > rules.min_per_word,
        );
        count += usize::from(*middle == rules.before_le && *last == rules.silent && !vowel(before));
    }
    count.max(rules.min_per_word)
}
