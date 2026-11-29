use std::path::Path;

use super::{FORMULAS, ReadingLevel, sentences, snippet, split_words};
use crate::{AppError, Config, Finding, Lint, Prose, globs};

const MIN_WORDS: usize = 5;

impl Lint {
    pub fn check(&self, path: &Path, text: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        for (index, line) in text.lines().enumerate() {
            for (col, word) in split_words(line) {
                if word.chars().count() >= self.min_word_length && !self.words.contains(&word) {
                    findings.push(finding(
                        path,
                        index + 1,
                        col,
                        format!("unknown word \"{word}\""),
                    ));
                }
            }
            for (col, symbol) in line.chars().enumerate() {
                if !symbol.is_ascii() && !self.symbols.contains(&symbol) {
                    findings.push(finding(
                        path,
                        index + 1,
                        col + 1,
                        format!("symbol '{symbol}' not allowed"),
                    ));
                }
            }
        }
        if let Some(prose) = &self.prose
            && prose.files.matched(path, false).is_whitelist()
        {
            for sentence in sentences(text) {
                if sentence.text.split_whitespace().count() < MIN_WORDS {
                    continue;
                }
                let grades = ReadingLevel::grades(&sentence.text);
                let over = grades.iter().filter(|&&grade| grade > prose.grade).count();
                if over >= prose.threshold {
                    let mean = grades.iter().sum::<f64>() / FORMULAS as f64;
                    let message = format!(
                        "grade {mean:.1} ({over}/{FORMULAS} formulas over {}): \"{}\"",
                        prose.grade,
                        snippet(&sentence.text)
                    );
                    findings.push(finding(path, sentence.line, 1, message));
                }
            }
        }
        findings
    }

    pub(crate) fn new(config: Config) -> AppError<Self> {
        let prose = match config.readability {
            Some(readability) => Some(Prose {
                files: globs(&readability.files, &[])?,
                grade: readability.grade,
                threshold: readability.threshold,
            }),
            None => None,
        };
        Ok(Self {
            min_word_length: config.min_word_length,
            prose,
            symbols: config.symbols.into_iter().collect(),
            words: config
                .words
                .iter()
                .map(|word| word.to_lowercase())
                .collect(),
        })
    }
}

fn finding(path: &Path, line: usize, col: usize, message: String) -> Finding {
    Finding {
        path: path.to_path_buf(),
        line,
        col,
        message,
    }
}
