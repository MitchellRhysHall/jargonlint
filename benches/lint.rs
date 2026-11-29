use core::hint::black_box;
use std::collections::HashSet;
use std::path::Path;

use criterion::{Criterion, criterion_group, criterion_main};
use jargonlint::{Globs, Lint, Num, Prose, ReadingLevel, sentences};

const CODE: &str = include_str!("../src/lib.rs");
const PROSE: &str = include_str!("../README.md");

fn bench(criterion: &mut Criterion) {
    let words: HashSet<String> = [CODE, PROSE]
        .iter()
        .flat_map(|text| text.lines())
        .flat_map(jargonlint::split_words)
        .map(|(_, word)| word)
        .collect();
    let lint = Lint {
        min_word_length: 4,
        prose: Globs::new(&["*.md".to_owned()], &[])
            .ok()
            .map(|files| Prose {
                files,
                grade: Num::from(9),
                threshold: 3,
            }),
        symbols: HashSet::new(),
        words,
    };
    let _: &mut Criterion = criterion
        .bench_function("check code", |bencher| {
            bencher.iter(|| lint.check(Path::new("lib.rs"), black_box(CODE)));
        })
        .bench_function("check prose", |bencher| {
            bencher.iter(|| lint.check(Path::new("README.md"), black_box(PROSE)));
        })
        .bench_function("sentences", |bencher| {
            bencher.iter(|| sentences(black_box(PROSE)));
        })
        .bench_function("grades", |bencher| {
            bencher.iter(|| {
                ReadingLevel::grades(black_box(
                    "The service restarts when the config file changes.",
                ))
            });
        });
}

criterion_group!(benches, bench);
criterion_main!(benches);
