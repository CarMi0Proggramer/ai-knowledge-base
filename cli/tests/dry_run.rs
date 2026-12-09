mod support;

use std::path::Path;
use support::kb_command_with_home;

fn assert_directory_is_empty(directory: &Path) {
    let entries: Vec<_> = std::fs::read_dir(directory)
        .expect("directory should be readable")
        .map(|entry| entry.expect("directory entry").path())
        .collect();
    assert!(
        entries.is_empty(),
        "expected {} to stay empty, found {entries:?}",
        directory.display()
    );
}

#[test]
fn global_install_dry_run_creates_nothing_in_home() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .assert()
        .success();
    assert_directory_is_empty(home.path());
}

#[test]
fn project_install_dry_run_creates_nothing_in_home_or_project() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    let project = tempfile::TempDir::new().expect("project temporary directory");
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
        .success();
    assert_directory_is_empty(home.path());
    assert_directory_is_empty(project.path());
}

#[test]
fn dry_run_groups_plan_by_agent_with_headings_and_blank_line_after_each() {
    let home = tempfile::TempDir::new().expect("HOME temporary directory");
    let output = kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .output()
        .expect("run kb");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");

    let claude_section = stdout.find("\nClaude\n").expect("Claude heading");
    let kiro_section = stdout
        .find("\n\nKiro\n")
        .expect("Kiro heading after a blank line");
    let antigravity_section = stdout
        .find("\n\nAntigravity\n")
        .expect("Antigravity heading after a blank line");
    assert!(claude_section < kiro_section);
    assert!(kiro_section < antigravity_section);
    assert!(stdout.ends_with("\n\n"));
}
