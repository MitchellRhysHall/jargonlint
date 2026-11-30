use crate::models::{Num, Str, UseKind};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem<'lint> {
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
    Nots {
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
