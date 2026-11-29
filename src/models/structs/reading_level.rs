use crate::models::Num;

#[derive(Debug)]
pub struct ReadingLevel {
    pub letters: Num,
    pub polysyllables: Num,
    pub syllables: Num,
    pub words: Num,
}
