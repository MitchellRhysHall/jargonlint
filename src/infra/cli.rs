use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::models::{
    Command, Format, InitRequest, Input, LintRequest, Num, Overrides, PruneFilter, PruneRequest,
    Str,
};

impl From<CommandCli> for Command {
    fn from(args: CommandCli) -> Self {
        match args {
            CommandCli::Init(init) => Self::Init(init.into()),
            CommandCli::Prune(prune) => Self::Prune(prune.into()),
        }
    }
}

#[derive(Subcommand)]
enum CommandCli {
    #[command(about = "Write a new config with the base words as its words list")]
    Init(InitCli),
    #[command(
        about = "Count each allowed word, list them fewest first, and drop the rare ones from the config"
    )]
    Prune(PruneCli),
}

impl From<FormatCli> for Format {
    fn from(arg: FormatCli) -> Self {
        match arg {
            FormatCli::Compact => Self::Compact,
            FormatCli::Stylish => Self::Stylish,
            FormatCli::Words => Self::Words,
            FormatCli::Unix => Self::Unix,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum FormatCli {
    Compact,
    Stylish,
    Words,
    Unix,
}

#[derive(Args)]
struct InitCli {
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write this config file instead of jargonlint.toml"
    )]
    config: Option<PathBuf>,
}

impl From<InitCli> for InitRequest {
    fn from(args: InitCli) -> Self {
        Self {
            config: args.config,
        }
    }
}

impl From<InputCli> for Input {
    fn from(args: InputCli) -> Self {
        Self {
            config: args.config,
            ignore_patterns: args.ignore_patterns,
            paths: args.paths,
            stdin: args.stdin,
            stdin_filename: args.stdin_filename,
        }
    }
}

#[derive(Args)]
struct InputCli {
    #[arg(short, long, value_name = "PATH", help = "Use this config file")]
    config: Option<PathBuf>,
    #[arg(
        long = "ignore-pattern",
        value_name = "GLOB",
        help = "Skip files matching this glob, on top of the config exclude list"
    )]
    ignore_patterns: Vec<Str>,
    #[arg(conflicts_with = "stdin", help = "Files and folders to lint")]
    paths: Vec<PathBuf>,
    #[arg(long, help = "Lint text read from stdin")]
    stdin: bool,
    #[arg(
        long,
        value_name = "PATH",
        requires = "stdin",
        help = "Path to report for stdin text; readability.include globs match it"
    )]
    stdin_filename: Option<PathBuf>,
}

#[derive(Parser)]
#[command(
    version,
    about,
    args_conflicts_with_subcommands = true,
    after_help = "Exit code 0 means clean, 1 means hits, and 2 means a config, read or write error."
)]
struct LintCli {
    #[command(subcommand)]
    command: Option<CommandCli>,
    #[arg(short, long, value_enum, help = "Output format")]
    format: Option<FormatCli>,
    #[command(flatten)]
    input: InputCli,
    #[arg(
        long,
        conflicts_with = "stdin",
        conflicts_with = "output_file",
        help = "List the files to lint, one per line, and lint none"
    )]
    list_files: bool,
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write the report to this file instead of stdout"
    )]
    output_file: Option<PathBuf>,
    #[command(flatten)]
    overrides: OverridesCli,
}

impl LintRequest {
    pub fn from_env() -> Self {
        LintCli::parse().into()
    }
}

impl From<LintCli> for LintRequest {
    fn from(args: LintCli) -> Self {
        Self {
            command: args.command.map(Into::into),
            format: args.format.map(Into::into),
            input: args.input.into(),
            list_files: args.list_files,
            output_file: args.output_file,
            overrides: args.overrides.into(),
        }
    }
}

impl From<OverridesCli> for Overrides {
    fn from(args: OverridesCli) -> Self {
        Self {
            cut_quotes_longer_than: args.cut_quotes_longer_than,
            formulas_over_grade: args.formulas_over_grade,
            max_grade: args.max_grade,
            skip_sentences_shorter_than: args.skip_sentences_shorter_than,
            skip_words_longer_than: args.skip_words_longer_than,
            skip_words_shorter_than: args.skip_words_shorter_than,
        }
    }
}

#[derive(Args)]
struct OverridesCli {
    #[arg(
        long,
        value_name = "COUNT",
        help = "Cut quoted sentences to this many chars"
    )]
    cut_quotes_longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Formulas over the grade that make a hit"
    )]
    formulas_over_grade: Option<usize>,
    #[arg(
        long,
        value_name = "GRADE",
        help = "Top reading grade a sentence may have"
    )]
    max_grade: Option<Num>,
    #[arg(long, value_name = "COUNT", help = "Skip sentences with fewer words")]
    skip_sentences_shorter_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with more letters")]
    skip_words_longer_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with fewer letters")]
    skip_words_shorter_than: Option<usize>,
}

#[derive(Args)]
struct PruneCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(long, help = "Count and list, but keep the config as it is")]
    dry_run: bool,
    #[command(flatten)]
    filter: PruneFilterCli,
    #[arg(short, long, value_enum, help = "Output format for --uses")]
    format: Option<FormatCli>,
    #[arg(long, help = "List each use of each word to drop")]
    uses: bool,
}

impl From<PruneFilterCli> for PruneFilter {
    fn from(args: PruneFilterCli) -> Self {
        Self {
            max_count: args.max_count,
            has_base: args.has_base,
            longer_than: args.longer_than,
            more_syllables_than: args.more_syllables_than,
            only_in: args.only_in,
            only_text: args.only_text,
            words: args.words,
        }
    }
}

#[derive(Args)]
struct PruneFilterCli {
    #[arg(
        long,
        value_name = "COUNT",
        help = "Drop words used this many times or fewer (0 if no other filter)"
    )]
    max_count: Option<usize>,
    #[arg(
        long,
        help = "Drop only words with a base form on the list, as in exits for exit"
    )]
    has_base: bool,
    #[arg(
        long,
        value_name = "LENGTH",
        help = "Drop words with more chars than this"
    )]
    longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Drop words with more syllables than this"
    )]
    more_syllables_than: Option<usize>,
    #[arg(
        long = "only-in",
        value_name = "GLOB",
        help = "Drop only words used in files matching this glob and no other files; may repeat"
    )]
    only_in: Vec<Str>,
    #[arg(
        long,
        help = "Drop only words used as text (markdown, string or comment), not as a name in code"
    )]
    only_text: bool,
    #[arg(
        long = "word",
        value_name = "WORD",
        help = "Drop only this word; may repeat"
    )]
    words: Vec<Str>,
}

impl From<PruneCli> for PruneRequest {
    fn from(args: PruneCli) -> Self {
        Self {
            input: args.input.into(),
            dry_run: args.dry_run,
            filter: args.filter.into(),
            format: args.format.map(Into::into),
            uses: args.uses,
        }
    }
}
