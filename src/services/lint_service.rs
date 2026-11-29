use crate::models::{
    AppError, Cli, Config, Dictionary, FileFindings, FilePath, Format, Globs, Lint, Prose, Report,
    Str,
};
use crate::repos::{ConsoleRepo, FileRepo, SyllableRepo};

#[derive(Debug)]
pub struct LintService;

impl LintService {
    pub(crate) fn lint(cli: Cli) -> AppError<bool> {
        let Cli {
            format,
            input,
            output_file,
        } = cli;
        let output = output_file.map(FilePath);
        let mut config = Config::parse(FileRepo::read(FilePath(input.config))?)?;
        config.exclude.extend(input.ignore_patterns);
        let mut files = Vec::new();
        if input.stdin {
            let source = ConsoleRepo::read_stdin(
                input
                    .stdin_filename
                    .map_or_else(|| FilePath::from("<text>"), FilePath),
            )?;
            let lint = build(config, SyllableRepo::dictionary())?;
            files.push(lint.check(source.path, &source.text));
            return report(&files, format, output);
        }
        let roots: Vec<FilePath> = input.paths.into_iter().map(FilePath).collect();
        let paths = FileRepo::walk(Globs::new(&config.include, &config.exclude)?, &roots)?;
        let lint = build(config, SyllableRepo::dictionary())?;
        for path in paths {
            let source = FileRepo::read(path)?;
            let found = lint.check(source.path, &source.text);
            if !found.findings.is_empty() {
                files.push(found);
            }
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        report(&files, format, output)
    }
}

fn build(config: Config, dictionary: &'static Dictionary) -> AppError<Lint> {
    let prose = match config.readability {
        Some(readability) => Some(Prose {
            files: Globs::new(&readability.files, &[])?,
            grade: readability.grade,
            threshold: readability.threshold,
        }),
        None => None,
    };
    Ok(Lint {
        dictionary,
        min_word_length: config.min_word_length,
        prose,
        symbols: config.symbols.into_iter().collect(),
        words: config
            .words
            .iter()
            .map(|word| Str::lowercase(word))
            .collect(),
    })
}

fn report(files: &[FileFindings<'_>], format: Format, output: Option<FilePath>) -> AppError<bool> {
    let report = Report { files, format };
    match output {
        Some(path) => FileRepo::write(path, &report)?,
        None => ConsoleRepo::stdout(&report)?,
    }
    Ok(files.is_empty())
}
