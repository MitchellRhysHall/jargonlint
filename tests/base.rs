use googletest::prelude::*;
use jargonlint::WordRepo;

#[gtest]
fn base_words_are_sorted_lowercase_letters() -> Result<()> {
    let words: Vec<&str> = WordRepo::base().lines().collect();
    verify_that!(words.len(), gt(10_000_usize))?;
    verify_that!(
        words.windows(2).all(|pair| pair.first() < pair.last()),
        eq(true)
    )?;
    verify_that!(
        words
            .iter()
            .all(|word| !word.is_empty()
                && word.chars().all(|ch| ch.is_ascii_lowercase() || ch == '\'')),
        eq(true)
    )
}
