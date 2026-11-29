use crate::models::Num;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem<'lint> {
    Grade {
        mean: Num,
        over: usize,
        limit: &'lint Num,
        snippet: String,
    },
    Symbol(char),
    UnknownWord(String),
}
