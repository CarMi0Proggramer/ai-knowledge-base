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
