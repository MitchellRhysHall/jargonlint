use crate::models::Problem;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding<'lint> {
    pub line: usize,
    pub col: usize,
    pub problem: Problem<'lint>,
}
