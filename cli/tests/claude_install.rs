mod support;

use kb::context::instruction_path_text;
use predicates::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

const BLOCK_START_LINE: &str = "<!-- kb:start -->";
const BLOCK_END_LINE: &str = "<!-- kb:end -->";
const USER_CONTENT: &str = "# My rules\n\nKeep this line exactly as it is.\n";

fn global_claude_md(home: &Path) -> PathBuf {
    home.join(".claude").join("CLAUDE.md")
}

fn backup_of(path: &Path) -> PathBuf {
    let mut file_name = path.file_name().expect("file name").to_os_string();
    file_name.push(".kb-bak");
    path.with_file_name(file_name)
}

fn install_claude(home: &Path) {
    kb_command_with_home(home)
        .args(["install", "--agent", "claude"])
        .assert()
        .success();
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).expect("file should be readable as UTF-8")
}

fn write_user_claude_md(home: &Path) -> PathBuf {
    let claude_md = global_claude_md(home);
    fs::create_dir_all(claude_md.parent().expect("parent directory")).expect("create .claude");
    fs::write(&claude_md, USER_CONTENT).expect("write user CLAUDE.md");
    claude_md
}

fn backup_files_in(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .expect("directory should be readable")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.to_string_lossy().contains(".kb-bak"))
        .collect()
}

#[test]
fn install_creates_claude_md_with_block_when_missing() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    let text = read_text(&global_claude_md(home.path()));
    assert!(text.starts_with(BLOCK_START_LINE));
    assert!(text.contains("kb-good-practices"));
    assert!(text.ends_with(&format!("{BLOCK_END_LINE}\n")));
}

#[test]
fn install_preserves_existing_content_and_appends_block() {
    let home = TempDir::new().expect("HOME temporary directory");
    let claude_md = write_user_claude_md(home.path());
    install_claude(home.path());

    let text = read_text(&claude_md);
    assert!(text.starts_with(USER_CONTENT));
    let block_start = text.find(BLOCK_START_LINE).expect("block start marker");
    assert!(block_start >= USER_CONTENT.len());
}

#[test]
fn install_twice_produces_same_file() {
    let home = TempDir::new().expect("HOME temporary directory");
    write_user_claude_md(home.path());
    install_claude(home.path());
    let after_first_install = read_text(&global_claude_md(home.path()));

    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude"])
        .assert()
        .success()
        .stdout(predicate::str::contains("nothing to change"));

    assert_eq!(
        read_text(&global_claude_md(home.path())),
        after_first_install
    );
}

#[test]
fn install_twice_with_crlf_claude_md_changes_nothing() {
    let home = TempDir::new().expect("HOME temporary directory");
    let claude_md = global_claude_md(home.path());
    let crlf_content = USER_CONTENT.replace('\n', "\r\n");
    fs::create_dir_all(claude_md.parent().expect("parent directory")).expect("create .claude");
    fs::write(&claude_md, &crlf_content).expect("write user CLAUDE.md");
    install_claude(home.path());
    let after_first_install = read_text(&claude_md);

    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude"])
        .assert()
        .success()
        .stdout(predicate::str::contains("nothing to change"));
    assert_eq!(read_text(&claude_md), after_first_install);

    kb_command_with_home(home.path())
        .args(["uninstall", "--agent", "claude"])
        .assert()
        .success();
    assert_eq!(read_text(&claude_md), crlf_content);
}

#[test]
fn install_creates_backup_of_existing_claude_md_once() {
    let home = TempDir::new().expect("HOME temporary directory");
    let claude_md = write_user_claude_md(home.path());
    install_claude(home.path());

    let outdated_block = read_text(&claude_md).replace("kb-good-practices", "outdated-skill");
    fs::write(&claude_md, outdated_block).expect("simulate an outdated stub");
    install_claude(home.path());

    assert_eq!(read_text(&backup_of(&claude_md)), USER_CONTENT);
    let claude_dir = claude_md.parent().expect("parent directory");
    assert_eq!(backup_files_in(claude_dir), vec![backup_of(&claude_md)]);
    assert!(read_text(&claude_md).contains("kb-good-practices"));
}

#[test]
fn dry_run_prints_plan_and_writes_nothing() {
    let home = TempDir::new().expect("HOME temporary directory");
    let expected_line = format!(
        "upsert block in {}",
        global_claude_md(home.path()).display()
    );

    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(expected_line));

    assert!(!home.path().join(".claude").exists());
}

#[test]
fn project_scope_writes_claude_md_in_project_dir() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude", "--scope", "project"])
        .arg("--project-dir")
        .arg(project.path())
        .assert()
        .success();

    assert!(read_text(&project.path().join("CLAUDE.md")).contains(BLOCK_START_LINE));
    assert!(!global_claude_md(home.path()).exists());
}

#[test]
fn stub_block_contains_both_markers_on_own_lines() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    let text = read_text(&global_claude_md(home.path()));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| **line == BLOCK_START_LINE)
            .count(),
        1
    );
    assert_eq!(
        lines.iter().filter(|line| **line == BLOCK_END_LINE).count(),
        1
    );
}

fn installed_block(home: &Path) -> String {
    let text = read_text(&global_claude_md(home));
    let start = text.find(BLOCK_START_LINE).expect("block start marker");
    let end = text.find(BLOCK_END_LINE).expect("block end marker");
    text[start..end].to_owned()
}

fn absolute_paths_in(block: &str, home: &Path) -> Vec<PathBuf> {
    let home_prefix = instruction_path_text(home);
    block
        .match_indices(&home_prefix)
        .map(|(start, _)| {
            let rest = &block[start..];
            let end = rest
                .find(|character: char| {
                    character == '`' || character == ',' || character.is_whitespace()
                })
                .unwrap_or(rest.len());
            PathBuf::from(&rest[..end])
        })
        .collect()
}

#[test]
fn installed_stub_has_no_placeholders() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    assert!(!installed_block(home.path()).contains("{{"));
}

#[test]
fn every_path_in_installed_stub_exists() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    let paths = absolute_paths_in(&installed_block(home.path()), home.path());
    assert!(
        paths.len() > 5,
        "expected the table and guide paths, got {paths:?}"
    );
    for path in paths {
        assert!(path.is_file(), "missing {}", path.display());
    }
}
