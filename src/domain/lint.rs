use crate::models::{
    FileFindings, FilePath, Finding, Lint, Num, Problem, ReadingLevel, Sentence, Str,
};

const MIN_WORDS: usize = 5;

impl Lint {
    pub fn check(&self, path: FilePath, text: &str) -> FileFindings<'_> {
        let mut findings = Vec::new();
        for (index, line) in text.lines().enumerate() {
            for (col, word) in Str::words(line) {
                if word.chars().count() >= self.min_word_length && !self.words.contains(&word) {
                    findings.push(Finding {
                        line: index + 1,
                        col,
                        problem: Problem::UnknownWord(word),
                    });
                }
            }
            for (col, symbol) in line.chars().enumerate() {
                if !symbol.is_ascii() && !self.symbols.contains(&symbol) {
                    findings.push(Finding {
                        line: index + 1,
                        col: col + 1,
                        problem: Problem::Symbol(symbol),
                    });
                }
            }
        }
        if let Some(prose) = &self.prose
            && prose.files.matches(&path)
        {
            for sentence in Sentence::parse(text) {
                if sentence.text.split_whitespace().count() < MIN_WORDS {
                    continue;
                }
                let grades = ReadingLevel::grades(&sentence.text, self.dictionary);
                let over = grades.iter().filter(|grade| **grade > prose.grade).count();
                if over >= prose.threshold {
                    let mean = grades.into_iter().sum::<Num>() / Num::from(ReadingLevel::FORMULAS);
                    findings.push(Finding {
                        line: sentence.line,
                        col: 1,
                        problem: Problem::Grade {
                            mean,
                            over,
                            limit: &prose.grade,
                            sentence: sentence.text,
                        },
                    });
                }
            }
        }
        FileFindings::new(path, findings)
    }
}
