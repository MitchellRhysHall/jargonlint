use crate::models::{
    FileFindings, FilePath, Finding, Lint, Num, Problem, ReadingLevel, Sentence, Str, StrBuf, Tally,
};

impl Lint {
    pub fn check(&self, path: FilePath, text: &str) -> FileFindings<'_> {
        let rules = &self.rules.text;
        let mut findings = Vec::new();
        let mut lower = StrBuf::new();
        for (line, number) in text.lines().zip(rules.first_line..) {
            for (col, piece) in rules.words(line) {
                let word = lowered(piece, &mut lower);
                if word.chars().count() >= self.min_word_length && !self.words.contains(word) {
                    findings.push(Finding {
                        line: number,
                        col,
                        problem: Problem::UnknownWord(Str::from(word)),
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

    pub fn tally(&self, text: &str, tally: &mut Tally<'_>) {
        let mut lower = StrBuf::new();
        for line in text.lines() {
            for (_, piece) in self.rules.text.words(line) {
                tally.add(lowered(piece, &mut lower));
            }
        }
    }
}

fn lowered<'word>(piece: &'word str, lower: &'word mut StrBuf) -> &'word str {
    if piece.chars().any(|ch| ch.to_lowercase().ne([ch])) {
        lower.clear();
        piece
            .chars()
            .flat_map(char::to_lowercase)
            .for_each(|ch| lower.push(ch));
        lower.as_str()
    } else {
        piece
    }
}
