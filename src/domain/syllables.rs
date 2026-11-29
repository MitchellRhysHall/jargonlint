use crate::models::{Dictionary, Str};

fn estimate(word: &str) -> usize {
    let letters: Vec<char> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    let mut count = 0_usize;
    let mut prev_vowel = false;
    for &letter in &letters {
        let vowel = is_vowel(letter);
        if vowel && !prev_vowel {
            count += 1;
        }
        prev_vowel = vowel;
    }
    if letters.last() == Some(&'e') && count > 1 {
        count -= 1;
    }
    if let [.., before, 'e', 's' | 'd'] = letters.as_slice()
        && !is_vowel(*before)
        && !matches!(before, 's' | 'x' | 'z' | 'c' | 'g' | 'h' | 't' | 'd')
        && count > 1
    {
        count -= 1;
    }
    if let [.., before, 'l', 'e'] = letters.as_slice()
        && !is_vowel(*before)
    {
        count += 1;
    }
    count.max(1)
}

const fn is_vowel(letter: char) -> bool {
    matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

pub fn syllables(word: &str, dictionary: &Dictionary) -> usize {
    dictionary
        .get(&Str::lowercase(word))
        .unwrap_or_else(|| estimate(word))
}
