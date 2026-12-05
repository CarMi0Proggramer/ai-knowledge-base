mod support;

use predicates::prelude::*;
use support::{kb_command, kb_command_with_home};

#[test]
fn help_lists_three_commands() {
    kb_command()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("install"))
        .stdout(predicate::str::contains("uninstall"))
        .stdout(predicate::str::contains("doctor"));
}

#[test]
fn unknown_option_fails() {
    kb_command()
        .args(["install", "--no-existe"])
        .assert()
        .failure();
}

#[test]
fn invalid_scope_fails() {
    kb_command()
        .args(["install", "--scope", "otro"])
        .assert()
        .failure();
}

#[test]
fn invalid_agent_fails() {
    kb_command()
        .args(["install", "--agent", "otro"])
        .assert()
        .failure();
}

#[test]
fn install_dry_run_succeeds() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("claude:"));
}

#[test]
fn doctor_rejects_dry_run() {
    kb_command()
        .args(["doctor", "--dry-run"])
        .assert()
        .failure();
}
