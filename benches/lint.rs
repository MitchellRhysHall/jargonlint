use core::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use jargonlint::{
    FilePath, Globs, Lint, Num, Prose, ReadingLevel, Set, Str, SyllableRepo, sentences,
};

const CODE: &str = include_str!("../src/lib.rs");
const PROSE: &str = include_str!("../README.md");

fn bench(criterion: &mut Criterion) {
    let words: Set<Str> = [CODE, PROSE]
        .iter()
        .flat_map(|text| text.lines())
        .flat_map(jargonlint::split_words)
        .map(|(_, word)| word)
        .collect();
    let lint = Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length: 4,
        prose: Globs::new(&[Str::from("*.md")], &[])
            .ok()
            .map(|files| Prose {
                files,
                grade: Num::from(9),
                threshold: 3,
            }),
        symbols: Set::new(),
        words,
    };
    let _: &mut Criterion = criterion
        .bench_function("check code", |bencher| {
            bencher.iter(|| lint.check(FilePath::from("lib.rs"), black_box(CODE)));
        })
        .bench_function("check prose", |bencher| {
            bencher.iter(|| lint.check(FilePath::from("README.md"), black_box(PROSE)));
        })
        .bench_function("sentences", |bencher| {
            bencher.iter(|| sentences(black_box(PROSE)));
        })
        .bench_function("grades", |bencher| {
            bencher.iter(|| {
                ReadingLevel::grades(
                    black_box("The service restarts when the config file changes."),
                    SyllableRepo::dictionary(),
                )
            });
        });
}

criterion_group!(benches, bench);
criterion_main!(benches);
