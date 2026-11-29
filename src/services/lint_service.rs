use crate::{
    AppError, Config, ConsoleRepo, FileFindings, FilePath, FileRepo, Globs, Input, Lint,
    LintService,
};

impl LintService {
    pub(crate) fn lint<Out, Finish>(input: Input, finish: Finish) -> AppError<Out>
    where
        Finish: FnOnce(&[FileFindings<'_>]) -> AppError<Out>,
    {
        let mut config = Config::parse(FileRepo::read(FilePath(input.config))?)?;
        config.exclude.extend(input.ignore_patterns);
        let mut files = Vec::new();
        if input.stdin {
            let source = ConsoleRepo::read_stdin(
                input
                    .stdin_filename
                    .map_or_else(|| FilePath::from("<text>"), FilePath),
            )?;
            let lint = Lint::new(config)?;
            files.push(lint.check(source.path, &source.text));
            return finish(&files);
        }
        let roots: Vec<FilePath> = input.paths.into_iter().map(FilePath).collect();
        let paths = FileRepo::walk(Globs::new(&config.include, &config.exclude)?, &roots)?;
        let lint = Lint::new(config)?;
        for path in paths {
            let source = FileRepo::read(path)?;
            let found = lint.check(source.path, &source.text);
            if !found.findings.is_empty() {
                files.push(found);
            }
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        finish(&files)
    }
}
