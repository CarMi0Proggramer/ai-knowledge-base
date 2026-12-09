mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

const USER_CLAUDE_MD: &str = "# My rules\n\nKeep this line exactly as it is.\n";
const CORRUPT_CLAUDE_MD: &str = "# Rules\n<!-- kb:start -->\nno end marker\n";
const FOREIGN_STEERING: &str = "# My own kb steering\n";
const SKILL_MARKER_FILE: &str = ".kb-managed";
const INDEX_SKILL: &str = "kb-good-practices";

fn claude_md(home: &Path) -> PathBuf {
    home.join(".claude").join("CLAUDE.md")
}

fn backup_of(path: &Path) -> PathBuf {
    let mut file_name = path.file_name().expect("file name").to_os_string();
    file_name.push(".kb-bak");
    path.with_file_name(file_name)
}

fn kiro_steering(root: &Path) -> PathBuf {
    root.join(".kiro").join("steering").join("kb.md")
}

fn run_kb(home: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    kb_command_with_home(home).args(args).assert()
}

fn project_command(home: &Path, project: &Path, args: &[&str]) -> Command {
    let mut command = kb_command_with_home(home);
    command
        .args(args)
        .args(["--scope", "project", "--project-dir"])
        .arg(project);
    command
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent directory")).expect("create parent");
    fs::write(path, contents).expect("write file");
}

fn snapshot(root: &Path) -> BTreeSet<(PathBuf, Option<Vec<u8>>)> {
    let mut entries = BTreeSet::new();
    collect_entries(root, root, &mut entries);
    entries
}

fn collect_entries(
    root: &Path,
    directory: &Path,
    entries: &mut BTreeSet<(PathBuf, Option<Vec<u8>>)>,
) {
    for entry in fs::read_dir(directory).expect("directory should be readable") {
        let path = entry.expect("directory entry").path();
        let relative = path.strip_prefix(root).expect("inside root").to_owned();
        if path.is_dir() {
            entries.insert((relative, None));
            collect_entries(root, &path, entries);
        } else {
            entries.insert((relative, Some(fs::read(&path).expect("readable file"))));
        }
    }
}

#[test]
fn install_then_uninstall_restores_claude_md_text() {
    let home = TempDir::new().expect("HOME temporary directory");
    write(&claude_md(home.path()), USER_CLAUDE_MD);

    run_kb(home.path(), &["install"]).success();
    run_kb(home.path(), &["uninstall"]).success();

    let text = fs::read_to_string(claude_md(home.path())).expect("CLAUDE.md kept");
    assert_eq!(text, USER_CLAUDE_MD);
}

#[test]
fn install_then_uninstall_leaves_no_leftover_tree() {
    let home = TempDir::new().expect("HOME temporary directory");

    run_kb(home.path(), &["install"]).success();
    run_kb(home.path(), &["uninstall"]).success();

    assert_eq!(snapshot(home.path()), BTreeSet::new());
}

#[test]
fn uninstall_deletes_claude_md_created_by_kb() {
    let home = TempDir::new().expect("HOME temporary directory");

    run_kb(home.path(), &["install", "--agent", "claude"]).success();
    assert!(claude_md(home.path()).exists());
    run_kb(home.path(), &["uninstall", "--agent", "claude"]).success();

    assert!(!claude_md(home.path()).exists());
    assert!(!backup_of(&claude_md(home.path())).exists());
}

#[test]
fn uninstall_keeps_unmanaged_skill_folders() {
    let home = TempDir::new().expect("HOME temporary directory");
    let foreign_skill = home.path().join(".claude/skills/my-skill/SKILL.md");
    write(&foreign_skill, "# Mine\n");

    run_kb(home.path(), &["install", "--agent", "claude"]).success();
    run_kb(home.path(), &["uninstall", "--agent", "claude"])
        .success()
        .stdout(predicate::str::contains("my-skill"));

    assert_eq!(
        fs::read_to_string(&foreign_skill).expect("kept"),
        "# Mine\n"
    );
    assert!(
        !home
            .path()
            .join(".claude/skills")
            .join(INDEX_SKILL)
            .exists()
    );
}

#[test]
fn uninstall_removes_managed_skill_left_by_older_version() {
    let home = TempDir::new().expect("HOME temporary directory");
    let old_skill = home.path().join(".kiro/skills/kb-retired");
    write(&old_skill.join(SKILL_MARKER_FILE), "");

    run_kb(home.path(), &["uninstall", "--agent", "kiro"]).success();

    assert!(!old_skill.exists());
}

#[test]
fn uninstall_keeps_unmanaged_kb_md() {
    let home = TempDir::new().expect("HOME temporary directory");
    write(&kiro_steering(home.path()), FOREIGN_STEERING);

    run_kb(home.path(), &["install", "--agent", "kiro"]).success();
    run_kb(home.path(), &["uninstall", "--agent", "kiro"])
        .success()
        .stdout(predicate::str::contains("kb.md"));

    let text = fs::read_to_string(kiro_steering(home.path())).expect("kept");
    assert_eq!(text, FOREIGN_STEERING);
}

#[test]
fn uninstall_keeps_backup_and_mentions_it() {
    let home = TempDir::new().expect("HOME temporary directory");
    write(&claude_md(home.path()), USER_CLAUDE_MD);
    let backup = backup_of(&claude_md(home.path()));

    run_kb(home.path(), &["install", "--agent", "claude"]).success();
    run_kb(home.path(), &["uninstall", "--agent", "claude"])
        .success()
        .stdout(predicate::str::contains("CLAUDE.md.kb-bak"));

    assert_eq!(
        fs::read_to_string(backup).expect("backup kept"),
        USER_CLAUDE_MD
    );
}

#[test]
fn uninstall_with_corrupt_block_fails_and_modifies_nothing() {
    let home = TempDir::new().expect("HOME temporary directory");
    run_kb(home.path(), &["install"]).success();
    write(&claude_md(home.path()), CORRUPT_CLAUDE_MD);
    let before = snapshot(home.path());

    run_kb(home.path(), &["uninstall"])
        .failure()
        .stderr(predicate::str::contains("corrupt kb block"));

    assert_eq!(snapshot(home.path()), before);
}

#[test]
fn uninstall_without_install_succeeds_with_note() {
    let home = TempDir::new().expect("HOME temporary directory");

    run_kb(home.path(), &["uninstall"])
        .success()
        .stdout(predicate::str::contains("nothing to change"))
        .stdout(predicate::str::contains(
            "note: claude: nothing installed by kb",
        ))
        .stdout(predicate::str::contains(
            "note: kiro: nothing installed by kb",
        ))
        .stdout(predicate::str::contains(
            "note: antigravity: nothing installed by kb",
        ));

    assert_eq!(snapshot(home.path()), BTreeSet::new());
}

#[test]
fn uninstall_dry_run_writes_nothing() {
    let home = TempDir::new().expect("HOME temporary directory");
    write(&claude_md(home.path()), USER_CLAUDE_MD);
    run_kb(home.path(), &["install"]).success();
    let before = snapshot(home.path());

    run_kb(home.path(), &["uninstall", "--dry-run"])
        .success()
        .stdout(predicate::str::contains("remove block from"))
        .stdout(predicate::str::contains("remove file"))
        .stdout(predicate::str::contains("remove directory if empty"));

    assert_eq!(snapshot(home.path()), before);
}

#[test]
fn uninstall_project_scope_cleans_project_dirs() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project temporary directory");
    write(&project.path().join("README.md"), "# Project\n");
    let before = snapshot(project.path());

    project_command(home.path(), project.path(), &["install"])
        .assert()
        .success();
    assert!(project.path().join("CLAUDE.md").exists());
    project_command(home.path(), project.path(), &["uninstall"])
        .assert()
        .success();

    assert_eq!(snapshot(project.path()), before);
    assert_eq!(snapshot(home.path()), BTreeSet::new());
}

#[test]
fn uninstall_agent_filter_only_touches_that_agent() {
    let home = TempDir::new().expect("HOME temporary directory");
    run_kb(home.path(), &["install"]).success();
    let claude_before = snapshot(&home.path().join(".claude"));
    let antigravity_before = snapshot(&home.path().join(".gemini").join("config"));

    run_kb(home.path(), &["uninstall", "--agent", "kiro"]).success();

    assert!(!home.path().join(".kiro").exists());
    assert_eq!(snapshot(&home.path().join(".claude")), claude_before);
    assert_eq!(
        snapshot(&home.path().join(".gemini").join("config")),
        antigravity_before
    );
}
