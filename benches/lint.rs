use core::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use jargonlint::{
    FilePath, Globs, Lint, Num, Prose, ReadingLevel, Sentence, Set, SettingsRepo, Str, SyllableRepo,
};

const CODE: &str = include_str!("../src/lib.rs");
const PROSE: &str = include_str!("../README.md");

fn bench(criterion: &mut Criterion) {
    let Ok(rules) = SettingsRepo::rules() else {
        return;
    };
    let dictionary = SyllableRepo::dictionary();
    let mut lint = Lint {
        dictionary,
        min_word_length: 4,
        prose: Globs::new(&rules.files, &[Str::from("*.md")], &[])
            .ok()
            .map(|files| Prose {
                files,
                grade: Num::from(9),
                min_words: 5,
                threshold: 3,
            }),
        rules,
        snippet_chars: 60,
        symbols: Set::new(),
        words: Set::new(),
    };
    lint.words = [CODE, PROSE]
        .iter()
        .flat_map(|text| text.lines())
        .flat_map(|line| lint.rules.text.words(line))
        .map(|(_, word)| Str::lowercase(word))
        .collect();
    let _: &mut Criterion = criterion
        .bench_function("check code", |bencher| {
            bencher.iter(|| lint.check(FilePath::from("lib.rs"), black_box(CODE)));
        })
        .bench_function("check prose", |bencher| {
            bencher.iter(|| lint.check(FilePath::from("README.md"), black_box(PROSE)));
        })
        .bench_function("sentences", |bencher| {
            bencher.iter(|| Sentence::parse(black_box(PROSE), &lint.rules.text));
        })
        .bench_function("grades", |bencher| {
            bencher.iter(|| {
                ReadingLevel::grades(
                    black_box("The service restarts when the config file changes."),
                    dictionary,
                    &lint.rules,
                )
            });
        });
}

criterion_group!(benches, bench);
criterion_main!(benches);
