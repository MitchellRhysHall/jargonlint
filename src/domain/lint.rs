use crate::models::{
    FileHits, FilePath, Hit, Lint, Num, Problem, ReadingLevel, Sentence, Set, Str, StrBuf, Tally,
    UseKind,
};

impl Lint {
    pub fn check(&self, path: FilePath, text: &str) -> FileHits<'_> {
        let rules = &self.rules.text;
        let mut hits = Vec::new();
        let mut lower = StrBuf::new();
        for (line, number) in text.lines().zip(rules.first_line..) {
            for (col, piece) in rules.words(line) {
                let word = lowered(piece, &mut lower);
                let length = word.chars().count();
                if length >= self.skip_words_shorter_than
                    && length <= self.skip_words_longer_than
                    && !self.words.contains(word)
                {
                    hits.push(Hit {
                        line: number,
                        col,
                        problem: Problem::UnknownWord(Str::from(word)),
                    });
                }
            }
            for (symbol, col) in line.chars().zip(rules.first_col..) {
                if !symbol.is_ascii() && !self.symbols.contains(&symbol) {
                    hits.push(Hit {
                        line: number,
                        col,
                        problem: Problem::Symbol(symbol),
                    });
                }
            }
        }
        if let Some(grade_rules) = &self.grade_rules
            && grade_rules.include.matches(&path)
        {
            for sentence in Sentence::parse(text, rules) {
                if sentence.text.split_whitespace().count()
                    < grade_rules.skip_sentences_shorter_than
                {
                    continue;
                }
                let grades = ReadingLevel::grades(&sentence.text, self.dictionary, &self.rules);
                let over = grades
                    .iter()
                    .filter(|grade| **grade > grade_rules.max_grade)
                    .count();
                if over >= grade_rules.formulas_over_grade {
                    let formulas = grades.len();
                    let mean = (grades.into_iter().sum::<Num>() / Num::from(formulas))
                        .round(&self.rules.rounding_scale);
                    hits.push(Hit {
                        line: sentence.line,
                        col: rules.first_col,
                        problem: Problem::Grade {
                            mean,
                            over,
                            formulas,
                            limit: &grade_rules.max_grade,
                            sentence: Str::snippet(
                                &sentence.text,
                                self.cut_quotes_longer_than,
                                rules.ellipsis,
                            ),
                        },
                    });
                }
            }
        }
        FileHits::new(path, hits)
    }

    fn each_use<Apply>(&self, path: &FilePath, text: &str, mut apply: Apply)
    where
        Apply: FnMut(usize, usize, &str, UseKind),
    {
        let rules = &self.rules.text;
        let prune = &self.rules.prune;
        let markdown = self
            .grade_rules
            .as_ref()
            .is_some_and(|grade_rules| grade_rules.include.matches(path));
        let mut lower = StrBuf::new();
        for (line, number) in text.lines().zip(rules.first_line..) {
            for (col, piece) in rules.words(line) {
                let Some(before) = line
                    .char_indices()
                    .nth(col - rules.first_col)
                    .and_then(|(start, _)| line.get(..start))
                else {
                    continue;
                };
                let quoted = before
                    .chars()
                    .filter(|&ch| ch == prune.string_mark)
                    .fold(false, |open, _| !open);
                let kind = if markdown
                    || quoted
                    || prune
                        .comment_marks
                        .iter()
                        .any(|mark| before.contains(mark.as_ref()))
                {
                    UseKind::Text
                } else {
                    UseKind::Name
                };
                apply(number, col, lowered(piece, &mut lower), kind);
            }
        }
    }

    pub fn names(&self, path: &FilePath, text: &str, tally: &mut Tally<'_>) {
        self.each_use(path, text, |_, _, word, kind| {
            if kind == UseKind::Name {
                tally.add(word);
            }
        });
    }

    pub fn tally(&self, text: &str, tally: &mut Tally<'_>) {
        let mut lower = StrBuf::new();
        for line in text.lines() {
            for (_, piece) in self.rules.text.words(line) {
                tally.add(lowered(piece, &mut lower));
            }
        }
    }

    pub fn uses(&self, path: FilePath, text: &str, drop: &Set<&str>) -> FileHits<'_> {
        let mut hits = Vec::new();
        self.each_use(&path, text, |line, col, word, kind| {
            if drop.contains(word) {
                hits.push(Hit {
                    line,
                    col,
                    problem: Problem::Use {
                        word: Str::from(word),
                        kind,
                    },
                });
            }
        });
        FileHits::new(path, hits)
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
