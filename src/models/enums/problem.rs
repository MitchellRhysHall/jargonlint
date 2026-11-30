use crate::models::{Num, Str, UseKind};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem<'lint> {
    Big {
        bytes: usize,
        limit: usize,
    },
    Grade {
        mean: Num,
        over: usize,
        formulas: usize,
        limit: &'lint Num,
        sentence: Str,
    },
    Long {
        words: usize,
        limit: usize,
        sentence: Str,
    },
    NegativeWords {
        count: usize,
        limit: usize,
        sentence: Str,
    },
    Symbol(char),
    UnknownWord {
        word: Str,
        kind: UseKind,
    },
    Use {
        word: Str,
        kind: UseKind,
    },
}
