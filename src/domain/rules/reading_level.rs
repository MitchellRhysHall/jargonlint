use super::syllables;

pub const FORMULAS: usize = 5;

#[derive(Debug)]
pub struct ReadingLevel {
    letters: f64,
    polysyllables: f64,
    syllables: f64,
    words: f64,
}

impl ReadingLevel {
    fn automated_readability(&self) -> f64 {
        4.71_f64.mul_add(
            self.letters / self.words,
            0.5_f64.mul_add(self.words, -21.43),
        )
    }

    fn coleman_liau(&self) -> f64 {
        0.0588_f64.mul_add(
            100.0 * (self.letters / self.words),
            -0.296 * (100.0 / self.words),
        ) - 15.8
    }

    fn flesch_kincaid(&self) -> f64 {
        0.39_f64.mul_add(
            self.words,
            11.8_f64.mul_add(self.syllables / self.words, -15.59),
        )
    }

    pub fn grades(sentence: &str) -> [f64; FORMULAS] {
        let level = Self::new(sentence);
        [
            level.flesch_kincaid(),
            level.gunning_fog(),
            level.smog(),
            level.coleman_liau(),
            level.automated_readability(),
        ]
    }

    fn gunning_fog(&self) -> f64 {
        0.4 * 100.0_f64.mul_add(self.polysyllables / self.words, self.words)
    }

    fn new(sentence: &str) -> Self {
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        Self {
            letters: words
                .iter()
                .map(|word| word.chars().filter(|ch| ch.is_alphabetic()).count())
                .sum::<usize>() as f64,
            polysyllables: words.iter().filter(|word| syllables(word) >= 3).count() as f64,
            syllables: words.iter().map(|word| syllables(word)).sum::<usize>() as f64,
            words: words.len().max(1) as f64,
        }
    }

    fn smog(&self) -> f64 {
        1.043_f64.mul_add((self.polysyllables * 30.0).sqrt(), 3.1291)
    }
}
