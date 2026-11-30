use core::fmt::Write as _;
use core::num::NonZeroUsize;

use toml_edit::{Array, DocumentMut, Value};

use crate::models::{AppError, Cause, Rules, RunError, Set, Source, Str, StrBuf};

impl Source {
    pub(crate) fn prune(self, rules: &Rules, drop: &Set<&str>) -> AppError<(Self, usize)> {
        let mut doc = match self.text.parse::<DocumentMut>() {
            Ok(doc) => doc,
            Err(error) => {
                return Err(RunError::Config {
                    path: self.path,
                    source: Cause(Box::new(error)),
                });
            }
        };
        let Some(words) = doc
            .get_mut(&rules.files.words)
            .and_then(|item| item.as_array_mut())
        else {
            return Err(RunError::NoWords { path: self.path });
        };
        let removed = retain(words, rules.text.newline, drop);
        let mut text = StrBuf::new();
        if let Err(error) = write!(text, "{doc}") {
            return Err(RunError::Write {
                path: self.path,
                source: Cause(Box::new(error)),
            });
        }
        Ok((
            Self {
                path: self.path,
                text: text.take(),
            },
            removed,
        ))
    }
}

fn prefix(value: &Value) -> Option<&str> {
    value.decor().prefix().and_then(|raw| raw.as_str())
}

fn retain(words: &mut Array, newline: char, drop: &Set<&str>) -> usize {
    let starts_line = |value: &Value| prefix(value).is_some_and(|text| text.contains(newline));
    let mut index = usize::MIN;
    let mut removed = usize::MIN;
    let mut line_start: Option<Str> = None;
    while let Some(value) = words.get(index) {
        let gone = value
            .as_str()
            .is_some_and(|word| drop.contains(Str::lowercase(word).as_ref()));
        if gone {
            let dropped = words.remove(index);
            removed += NonZeroUsize::MIN.get();
            if line_start.is_none() && starts_line(&dropped) {
                line_start = prefix(&dropped).map(Str::from);
            }
        } else {
            if let Some(start) = line_start.take()
                && let Some(kept) = words.get_mut(index)
                && !starts_line(kept)
            {
                kept.decor_mut().set_prefix(start.as_ref());
            }
            index += NonZeroUsize::MIN.get();
        }
    }
    removed
}
