use crate::models::{Num, Str};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem<'lint> {
    Grade {
        mean: Num,
        over: usize,
        limit: &'lint Num,
        sentence: Str,
    },
    Symbol(char),
    UnknownWord(Str),
}
