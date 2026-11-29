use std::fs;
use std::io::Write as _;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};

const CONFIG: &str = "include = [\"**/*.md\"]\nwords = [\"word\"]\n";

fn folder(case: &str, config: &str) -> Result<PathBuf> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    if dir.exists() {
        fs::remove_dir_all(&dir).or_fail()?;
    }
    fs::create_dir_all(&dir).or_fail()?;
    fs::write(dir.join("jargonlint.toml"), config).or_fail()?;
    Ok(dir)
}

fn lint_folder(dir: &Path) -> Result<Output> {
    run(dir, &[dir.to_str().or_fail()?], &[])
}

fn run(dir: &Path, args: &[&str], stdin: &[u8]) -> Result<Output> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("--config")
        .arg(dir.join("jargonlint.toml"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .or_fail()?;
    child.stdin.take().or_fail()?.write_all(stdin).or_fail()?;
    child.wait_with_output().or_fail()
}

#[gtest]
fn clean_exits_zero_and_findings_exit_one() -> Result<()> {
    let dir = folder("findings", CONFIG)?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))?;
    fs::write(dir.join("b.md"), "unknown\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(1)))
}

#[gtest]
fn missing_default_config_means_defaults() -> Result<()> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("defaults");
    fs::create_dir_all(&dir).or_fail()?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(1)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("defaults")
    )?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(2)))
}

#[gtest]
fn clean_stdin_exits_zero_and_prints_nothing() -> Result<()> {
    let dir = folder("stdin", CONFIG)?;
    let output = run(&dir, &["--stdin"], b"word\n")?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(output.stdout, is_empty())
}

#[gtest]
fn exclude_applies_to_absolute_paths() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let skip = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("exclude")
        .join("skip");
    let mut config = StrBuf::new();
    config.push_str(CONFIG);
    config.push_str("exclude = [\"");
    config.push_str(skip.strip_prefix(root).or_fail()?.to_str().or_fail()?);
    config.push_str("/**\"]\n");
    let dir = folder("exclude", config.as_str())?;
    fs::create_dir_all(&skip).or_fail()?;
    fs::write(skip.join("a.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn symlinked_folder_is_skipped() -> Result<()> {
    let dir = folder("symlink", CONFIG)?;
    fs::create_dir_all(dir.join("docs")).or_fail()?;
    fs::write(dir.join("docs").join("a.md"), "word\n").or_fail()?;
    symlink(dir.join("docs"), dir.join("link.md")).or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn unreadable_file_still_reports_the_rest() -> Result<()> {
    let dir = folder("unreadable", CONFIG)?;
    fs::write(dir.join("a.md"), b"word \xe9\n").or_fail()?;
    fs::write(dir.join("b.md"), "unknown\n").or_fail()?;
    let output = lint_folder(&dir)?;
    verify_that!(output.status.code(), some(eq(2)))?;
    verify_that!(
        output.stdout.windows(4).any(|part| part == b"b.md"),
        eq(true)
    )
}
