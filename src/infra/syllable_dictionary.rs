use core::num::NonZeroUsize;

use phf::Map;

use crate::models::{Num, ReadingLevel, Rules, Str, SyllableRules};

#[derive(Debug)]
pub struct SyllableDictionary(pub Map<&'static str, u8>);

impl SyllableDictionary {
    pub(crate) fn level(
        &self,
        sentence: &str,
        rules: &Rules,
        estimate: fn(&str, &SyllableRules) -> usize,
    ) -> ReadingLevel {
        let count = Num::from;
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        let (total, polysyllables) = words
            .iter()
            .map(|word| self.syllables(word, &rules.syllables, estimate))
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

    pub fn syllables(
        &self,
        word: &str,
        rules: &SyllableRules,
        estimate: fn(&str, &SyllableRules) -> usize,
    ) -> usize {
        let word = word.trim_matches(|ch: char| !ch.is_alphabetic());
        let found = if word.is_ascii() && !word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            self.0.get(word)
        } else {
            self.0.get(Str::lowercase(word).as_ref())
        };
        match found {
            Some(&count) => usize::from(count).max(rules.min_per_word),
            None => estimate(word, rules),
        }
    }
}
