use crate::models::{Dictionary, Lazy};

static CMUDICT: Lazy<Dictionary> = Lazy::new(SyllableRepo::parse);

#[derive(Debug)]
pub struct SyllableRepo;

impl SyllableRepo {
    pub(crate) fn count(word: &str) -> Option<usize> {
        CMUDICT.get(word)
    }

    fn parse() -> Dictionary {
        include_str!("../../assets/cmudict/cmudict.dict")
            .lines()
            .filter_map(entry)
            .collect()
    }
}

fn entry(line: &'static str) -> Option<(&'static str, usize)> {
    let mut tokens = line.split_whitespace().take_while(|token| *token != "#");
    let word = tokens.next().filter(|word| !word.contains('('))?;
    let count = tokens
        .filter(|phone| phone.ends_with(|ch: char| ch.is_ascii_digit()))
        .count();
    Some((word, count))
}
