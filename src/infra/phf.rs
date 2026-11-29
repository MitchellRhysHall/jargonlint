use phf::Map;

use crate::models::{Dictionary, Num, ReadingLevel, Str};

impl Dictionary {
    pub(crate) fn level(&self, sentence: &str) -> ReadingLevel {
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        let (total, polysyllables) = words
            .iter()
            .map(|word| self.syllables(word))
            .fold((0, 0), |(total, many), count| {
                (total + count, many + usize::from(count >= 3))
            });
        ReadingLevel {
            letters: Num::from(
                words
                    .iter()
                    .map(|word| word.chars().filter(|ch| ch.is_alphabetic()).count())
                    .sum::<usize>(),
            ),
            polysyllables: Num::from(polysyllables),
            syllables: Num::from(total),
            words: Num::from(words.len().max(1)),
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

    pub fn syllables(&self, word: &str) -> usize {
        let found = if word.is_ascii() && !word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            self.0.get(word)
        } else {
            self.0.get(Str::lowercase(word).as_ref())
        };
        match found {
            Some(&count) => usize::from(count),
            None => estimate(word),
        }
    }
}

fn estimate(word: &str) -> usize {
    let letters: Vec<char> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    let mut count = 0_usize;
    let mut prev_vowel = false;
    for &letter in &letters {
        let vowel = is_vowel(letter);
        if vowel && !prev_vowel {
            count += 1;
        }
        prev_vowel = vowel;
    }
    if letters.last() == Some(&'e') && count > 1 {
        count -= 1;
    }
    if let [.., before, 'e', 's' | 'd'] = letters.as_slice()
        && !is_vowel(*before)
        && !matches!(before, 's' | 'x' | 'z' | 'c' | 'g' | 'h' | 't' | 'd')
        && count > 1
    {
        count -= 1;
    }
    if let [.., before, 'l', 'e'] = letters.as_slice()
        && !is_vowel(*before)
    {
        count += 1;
    }
    count.max(1)
}

const fn is_vowel(letter: char) -> bool {
    matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}
