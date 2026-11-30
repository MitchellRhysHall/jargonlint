use crate::models::{AppError, FilePath, InitRequest, LintResponse, Log, Rules, Source};
use crate::repos::{FileRepo, SettingsRepo, WordRepo};

#[derive(Debug)]
pub struct InitService;

impl InitService {
    pub(crate) fn init(request: InitRequest) -> LintResponse {
        let rules = match SettingsRepo::rules() {
            Ok(rules) => rules,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        match run(request, &rules) {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(rules.exit_failed)
            }
        }
    }
}

fn run(request: InitRequest, rules: &Rules) -> AppError<()> {
    let config = request
        .config
        .map_or_else(|| FilePath::from(rules.files.config.as_ref()), FilePath);
    let (source, count) = Source::init(config, rules, SettingsRepo::defaults(), WordRepo::base())?;
    let path = FileRepo::create(source)?;
    Log::wrote(count, &path);
    Ok(())
}
