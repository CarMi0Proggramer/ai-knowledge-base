mod support;

use predicates::prelude::*;
use std::path::Path;
use support::{expected_home_variable, kb_command_with_home, kb_command_without_home};
use tempfile::TempDir;

fn line_for(label: &str, directory: &Path) -> String {
    format!("{label}: {}", directory.display())
}

#[test]
fn missing_home_fails_with_clear_message() {
    kb_command_without_home()
        .args(["install", "--dry-run"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(expected_home_variable()));
}

#[test]
fn empty_home_fails() {
    kb_command_with_home(Path::new(""))
        .args(["install", "--dry-run"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(expected_home_variable()));
}

#[test]
fn project_scope_prints_project_dirs() {
    let home = TempDir::new().expect("temporary HOME directory");
    let project = TempDir::new().expect("temporary project directory");

    kb_command_with_home(home.path())
        .args([
            "install",
            "--dry-run",
            "--scope",
            "project",
            "--project-dir",
        ])
        .arg(project.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(line_for(
            "claude",
            &project.path().join(".claude"),
        )))
        .stdout(predicate::str::contains(line_for(
            "kiro",
            &project.path().join(".kiro"),
        )))
        .stdout(predicate::str::contains(line_for(
            "antigravity",
            &project.path().join(".agents"),
        )));
}

#[test]
fn global_scope_prints_home_dirs() {
    let home = TempDir::new().expect("temporary HOME directory");

    kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(line_for(
            "claude",
            &home.path().join(".claude"),
        )))
        .stdout(predicate::str::contains(line_for(
            "kiro",
            &home.path().join(".kiro"),
        )))
        .stdout(predicate::str::contains(line_for(
            "antigravity",
            &home.path().join(".gemini").join("config"),
        )));
}

#[test]
fn agent_filter_limits_output() {
    let home = TempDir::new().expect("temporary HOME directory");

    kb_command_with_home(home.path())
        .args(["install", "--dry-run", "--agent", "claude"])
        .assert()
        .success()
        .stdout(predicate::str::contains("claude:"))
        .stdout(predicate::str::contains("kiro:").not())
        .stdout(predicate::str::contains("antigravity:").not());
}
