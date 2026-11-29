use super::{FORMULAS, sentences, snippet, split_words};
use crate::models::{
    AppError, Config, Dictionary, FileFindings, FilePath, Finding, Globs, Lint, Num, Problem,
    Prose, ReadingLevel, Str,
};

const MIN_WORDS: usize = 5;

impl Lint {
    pub fn check(&self, path: FilePath, text: &str) -> FileFindings<'_> {
        let mut findings = Vec::new();
        for (index, line) in text.lines().enumerate() {
            for (col, word) in split_words(line) {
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
            for sentence in sentences(text) {
                if sentence.text.split_whitespace().count() < MIN_WORDS {
                    continue;
                }
                let grades = ReadingLevel::grades(&sentence.text, self.dictionary);
                let over = grades.iter().filter(|grade| **grade > prose.grade).count();
                if over >= prose.threshold {
                    let mean = grades.into_iter().sum::<Num>() / Num::from(FORMULAS);
                    findings.push(Finding {
                        line: sentence.line,
                        col: 1,
                        problem: Problem::Grade {
                            mean,
                            over,
                            limit: &prose.grade,
                            snippet: snippet(&sentence.text),
                        },
                    });
                }
            }
        }
        findings.sort();
        FileFindings { path, findings }
    }

    pub(crate) fn new(config: Config, dictionary: &'static Dictionary) -> AppError<Self> {
        let prose = match config.readability {
            Some(readability) => Some(Prose {
                files: Globs::new(&readability.files, &[])?,
                grade: readability.grade,
                threshold: readability.threshold,
            }),
            None => None,
        };
        Ok(Self {
            dictionary,
            min_word_length: config.min_word_length,
            prose,
            symbols: config.symbols.into_iter().collect(),
            words: config
                .words
                .iter()
                .map(|word| Str::lowercase(word))
                .collect(),
        })
    }
}
