use crate::models::{
    AppError, Builtin, Config, FilePath, Input, LintResponse, Log, PruneRequest, ReadingLevel,
    Source, Tally,
};
use crate::repos::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::services::lint_service::{build, walk};

#[derive(Debug)]
pub struct PruneService;

impl PruneService {
    pub(crate) fn prune(request: PruneRequest) -> LintResponse {
        let builtin = match SettingsRepo::builtin() {
            Ok(builtin) => builtin,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        let PruneRequest {
            mut input,
            max_count,
            longer_than,
            more_syllables_than,
        } = request;
        let (config, user) = match config(&mut input, &builtin) {
            Ok(loaded) => loaded,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        match run(
            input,
            max_count,
            longer_than,
            more_syllables_than,
            user,
            config,
        ) {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(failed)
            }
        }
    }
}

fn config(input: &mut Input, builtin: &Builtin) -> AppError<(Config, Source)> {
    let path = input
        .config
        .take()
        .map_or_else(|| FilePath::from(builtin.files.config.as_ref()), FilePath);
    let (mut config, user) = Config::layered(SettingsRepo::defaults(), FileRepo::read(path)?)?;
    config.exclude.append(&mut input.ignore_patterns);
    Ok((config, user))
}

fn run(
    input: Input,
    max_count: Option<usize>,
    longer_than: Option<usize>,
    more_syllables_than: Option<usize>,
    user: Source,
    config: Config,
) -> AppError<()> {
    let file_rules = &config.rules.files;
    let stdout = FilePath::from(file_rules.stdout.as_ref());
    let mut sources = Vec::new();
    if input.stdin {
        sources.push(ConsoleRepo::read_stdin(input.stdin_filename.map_or_else(
            || FilePath::from(file_rules.stdin.as_ref()),
            FilePath,
        ))?);
    } else {
        for path in walk(input, &config)? {
            if !path.same(&user.path) {
                sources.push(FileRepo::read(path)?);
            }
        }
    }
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    for source in &sources {
        lint.tally(&source.text, &mut tally);
    }
    ConsoleRepo::tally(stdout, &tally)?;
    let drop = tally.matching(max_count, longer_than, more_syllables_than, |word| {
        ReadingLevel::syllables(word, lint.dictionary, &lint.rules.syllables)
    });
    let (pruned, removed) = user.prune(&lint.rules, &drop)?;
    Log::pruned(removed, &pruned.path);
    FileRepo::save(pruned)
}
