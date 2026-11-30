use heck::ToTitleCase as _;

use crate::models::{Str, TextRules};

impl TextRules {
    pub fn words(&self, line: &str) -> Vec<(usize, Str)> {
        let mut found = Vec::new();
        let mut col = self.first_col;
        let mut seen = usize::MIN;
        for (start, token) in self.word.find_iter(line) {
            col += line
                .get(seen..start)
                .map_or(usize::MIN, |gap| gap.chars().count());
            seen = start + token.len();
            if token.starts_with(self.escape) {
                col += token.chars().count();
                continue;
            }
            if token.contains(self.apostrophe) || !token.chars().any(char::is_uppercase) {
                found.push((col, Str::lowercase(token)));
                col += token.chars().count();
                continue;
            }
            for piece in token.to_title_case().split_whitespace() {
                found.push((col, Str::lowercase(piece)));
                col += piece.chars().count();
            }
        }
        found
    }
}
