use crate::models::{
    FileFindings, FilePath, Finding, Lint, Num, Problem, ReadingLevel, Sentence, Str,
};

impl Lint {
    pub fn check(&self, path: FilePath, text: &str) -> FileFindings<'_> {
        let rules = &self.rules.text;
        let mut findings = Vec::new();
        for (line, number) in text.lines().zip(rules.first_line..) {
            for (col, word) in Str::words(line, rules) {
                if word.chars().count() >= self.min_word_length && !self.words.contains(&word) {
                    findings.push(Finding {
                        line: number,
                        col,
                        problem: Problem::UnknownWord(word),
                    });
                }
            }
            for (symbol, col) in line.chars().zip(rules.first_col..) {
                if !symbol.is_ascii() && !self.symbols.contains(&symbol) {
                    findings.push(Finding {
                        line: number,
                        col,
                        problem: Problem::Symbol(symbol),
                    });
                }
            }
        }
        if let Some(prose) = &self.prose
            && prose.files.matches(&path)
        {
            for sentence in Sentence::parse(text, rules) {
                if sentence.text.split_whitespace().count() < prose.min_words {
                    continue;
                }
                let grades = ReadingLevel::grades(&sentence.text, self.dictionary, &self.rules);
                let over = grades.iter().filter(|grade| **grade > prose.grade).count();
                if over >= prose.threshold {
                    let formulas = grades.len();
                    let mean = (grades.into_iter().sum::<Num>() / Num::from(formulas))
                        .round(&self.rules.scale);
                    findings.push(Finding {
                        line: sentence.line,
                        col: rules.first_col,
                        problem: Problem::Grade {
                            mean,
                            over,
                            formulas,
                            limit: &prose.grade,
                            sentence: Str::snippet(
                                &sentence.text,
                                self.snippet_chars,
                                rules.ellipsis,
                            ),
                        },
                    });
                }
            }
        }
        FileFindings::new(path, findings)
    }
}
