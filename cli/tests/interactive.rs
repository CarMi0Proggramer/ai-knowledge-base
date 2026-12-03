mod support;

use predicates::prelude::*;
use support::{kb_command, kb_command_with_home};

const ESCAPE_CHARACTER: &str = "\u{1b}";

#[test]
fn no_arguments_without_terminal_prints_help_and_fails() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    kb_command_with_home(home.path())
        .write_stdin("")
        .assert()
        .failure()
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("Usage:"))
        .stderr(predicate::str::contains("install"))
        .stderr(predicate::str::contains("doctor"));
}

#[test]
fn dry_run_output_has_no_escape_codes_when_piped() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(ESCAPE_CHARACTER).not())
        .stderr(predicate::str::contains(ESCAPE_CHARACTER).not());
}

#[test]
fn dry_run_output_is_plain_even_when_color_is_forced_by_environment_without_terminal() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    kb_command_with_home(home.path())
        .env("CLICOLOR_FORCE", "1")
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(ESCAPE_CHARACTER).not());
}

#[test]
fn flags_still_work_exactly_as_before() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    let claude_line = format!("claude: {}", home.path().join(".claude").display());
    let kiro_line = format!("kiro: {}", home.path().join(".kiro").display());

    kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(claude_line))
        .stdout(predicate::str::contains(kiro_line))
        .stdout(predicate::str::is_match(r"(?m)^skill: kb-[a-z-]+ \((own|vendor)\)$").unwrap())
        .stdout(predicate::str::is_match(r"(?m)^knowledge files: \d+$").unwrap());
}

#[test]
fn commands_without_implementation_keep_their_plain_message() {
    kb_command()
        .arg("doctor")
        .env("HOME", "/nonexistent-home-for-test")
        .env("USERPROFILE", "/nonexistent-home-for-test")
        .assert()
        .success()
        .stdout(predicate::eq("doctor: not implemented\n"));
}
