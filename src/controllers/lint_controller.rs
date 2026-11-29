use crate::{Cli, ConsoleRepo, Exit, FilePath, FileRepo, LintController, LintService, Log, Report};

impl LintController {
    pub fn lint(cli: Cli) -> Exit {
        let Cli {
            format,
            input,
            output_file,
        } = cli;
        let outcome = LintService::lint(input, |files| {
            let report = Report { files, format };
            match output_file {
                Some(path) => FileRepo::write(FilePath(path), &report)?,
                None => ConsoleRepo::stdout(&report)?,
            }
            Ok(files.is_empty())
        });
        match outcome {
            Ok(true) => Exit::Clean,
            Ok(false) => Exit::Findings,
            Err(error) => {
                Log::failed(&error);
                Exit::Failed
            }
        }
    }
}
