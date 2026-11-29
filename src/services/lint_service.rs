use crate::models::{
    AppError, Cli, Config, FileFindings, FilePath, Format, Globs, Lint, Overrides, Prose, Report,
    Rules, Str,
};
use crate::repos::{ConsoleRepo, FileRepo, SettingsRepo, SyllableRepo};

#[derive(Debug)]
pub struct LintService;

impl LintService {
    pub(crate) fn lint(cli: Cli, rules: Rules) -> AppError<bool> {
        let Cli {
            format,
            input,
            output_file,
            overrides,
        } = cli;
        let output = output_file.map(FilePath);
        let config_path = input
            .config
            .map_or_else(|| FilePath::from(rules.files.config.as_ref()), FilePath);
        let mut config = Config::layered(SettingsRepo::defaults(), FileRepo::read(config_path)?)?;
        apply(&mut config, overrides);
        config.exclude.extend(input.ignore_patterns);
        let format = match format {
            Some(format) => format,
            None => config.format,
        };
        let stdout = FilePath::from(rules.files.stdout.as_ref());
        let mut files = Vec::new();
        if input.stdin {
            let source = ConsoleRepo::read_stdin(
                input
                    .stdin_filename
                    .map_or_else(|| FilePath::from(rules.files.stdin.as_ref()), FilePath),
            )?;
            let lint = build(config, rules)?;
            files.push(lint.check(source.path, &source.text));
            return report(&files, format, output, stdout);
        }
        let roots: Vec<FilePath> = if input.paths.is_empty() {
            rules
                .files
                .paths
                .iter()
                .map(|path| FilePath::from(path.as_ref()))
                .collect()
        } else {
            input.paths.into_iter().map(FilePath).collect()
        };
        let globs = Globs::new(&rules.files, &config.include, &config.exclude)?;
        let paths = FileRepo::walk(globs, &rules.files, &roots)?;
        let lint = build(config, rules)?;
        for path in paths {
            let source = FileRepo::read(path)?;
            let found = lint.check(source.path, &source.text);
            if !found.findings.is_empty() {
                files.push(found);
            }
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        report(&files, format, output, stdout)
    }

    pub(crate) fn rules() -> AppError<Rules> {
        SettingsRepo::rules()
    }
}

fn apply(config: &mut Config, overrides: Overrides) {
    let Overrides {
        grade,
        min_words,
        min_word_length,
        snippet_chars,
        threshold,
    } = overrides;
    let readability = &mut config.readability;
    if let Some(grade) = grade {
        readability.grade = grade;
    }
    if let Some(min_words) = min_words {
        readability.min_words = min_words;
    }
    if let Some(threshold) = threshold {
        readability.threshold = threshold;
    }
    if let Some(min_word_length) = min_word_length {
        config.min_word_length = min_word_length;
    }
    if let Some(snippet_chars) = snippet_chars {
        config.snippet_chars = snippet_chars;
    }
}

fn build(config: Config, rules: Rules) -> AppError<Lint> {
    let readability = config.readability;
    let prose = if readability.files.is_empty() {
        None
    } else {
        Some(Prose {
            files: Globs::new(&rules.files, &readability.files, &[])?,
            grade: readability.grade,
            min_words: readability.min_words,
            threshold: readability.threshold,
        })
    };
    Ok(Lint {
        dictionary: SyllableRepo::dictionary(),
        min_word_length: config.min_word_length,
        prose,
        rules,
        snippet_chars: config.snippet_chars,
        symbols: config.symbols.into_iter().collect(),
        words: config
            .words
            .iter()
            .map(|word| Str::lowercase(word))
            .collect(),
    })
}

fn report(
    files: &[FileFindings<'_>],
    format: Format,
    output: Option<FilePath>,
    stdout: FilePath,
) -> AppError<bool> {
    let report = Report { files, format };
    match output {
        Some(path) => FileRepo::write(path, &report)?,
        None => ConsoleRepo::stdout(stdout, &report)?,
    }
    Ok(files.is_empty())
}
