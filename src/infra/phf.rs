use core::num::NonZeroUsize;

use phf::Map;

use crate::models::{Dictionary, Num, ReadingLevel, Rules, Str, SyllableRules};

impl Dictionary {
    pub(crate) fn level(&self, sentence: &str, rules: &Rules) -> ReadingLevel {
        let count = |value| Num::count(value, rules.precision);
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        let (total, polysyllables) = words
            .iter()
            .map(|word| self.syllables(word, &rules.syllables))
            .fold((usize::MIN, usize::MIN), |(total, many), syllables| {
                (
                    total + syllables,
                    many + usize::from(syllables >= rules.formulas.polysyllable),
                )
            });
        ReadingLevel {
            letters: count(
                words
                    .iter()
                    .map(|word| word.chars().filter(|ch| ch.is_alphabetic()).count())
                    .sum::<usize>(),
            ),
            polysyllables: count(polysyllables),
            syllables: count(total),
            words: count(words.len().max(NonZeroUsize::MIN.get())),
        }
    }

    pub(crate) const fn new(
        key: u64,
        disps: &'static [(u32, u32)],
        entries: &'static [(&'static str, u8)],
    ) -> Self {
        Self(Map {
            key,
            disps,
            entries,
        })
    }

    pub fn syllables(&self, word: &str, rules: &SyllableRules) -> usize {
        let found = if word.is_ascii() && !word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            self.0.get(word)
        } else {
            self.0.get(Str::lowercase(word).as_ref())
        };
        match found {
            Some(&count) => usize::from(count),
            None => estimate(word, rules),
        }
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
    count -= usize::from(letters.last() == Some(&rules.silent) && count > rules.least);
    if let [.., before, middle, last] = letters.as_slice() {
        count -= usize::from(
            *middle == rules.silent
                && rules.plural_ends.contains(last)
                && !vowel(before)
                && !rules.keep_before.contains(before)
                && count > rules.least,
        );
        count += usize::from(*middle == rules.before_le && *last == rules.silent && !vowel(before));
    }
    count.max(rules.least)
}
