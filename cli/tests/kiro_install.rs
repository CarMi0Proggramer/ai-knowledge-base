mod support;

use predicates::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

const FRONTMATTER: &str = "---\ninclusion: always\n---\n";
const MANAGED_MARKER_LINE: &str = "<!-- kb:managed -->";
const SKILL_MARKER_FILE: &str = ".kb-managed";
const INDEX_SKILL: &str = "kb-good-practices";
const FOREIGN_STEERING: &str = "# My own kb steering\n";

fn kiro_dir(root: &Path) -> PathBuf {
    root.join(".kiro")
}

fn steering_file(root: &Path) -> PathBuf {
    kiro_dir(root).join("steering").join("kb.md")
}

fn skills_dir(root: &Path) -> PathBuf {
    kiro_dir(root).join("skills")
}

fn install_kiro(home: &Path) {
    kb_command_with_home(home)
        .args(["install", "--agent", "kiro"])
        .assert()
        .success();
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).expect("file should be readable as UTF-8")
}

fn snapshot_tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut tree = BTreeMap::new();
    collect_files(root, root, &mut tree);
    tree
}

fn collect_files(root: &Path, directory: &Path, tree: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(directory).expect("directory should be readable") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            collect_files(root, &path, tree);
        } else {
            let relative = path.strip_prefix(root).expect("inside root").to_owned();
            tree.insert(relative, fs::read(&path).expect("file should be readable"));
        }
    }
}

#[test]
fn install_creates_steering_file_with_frontmatter_first() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_kiro(home.path());

    assert!(read_text(&steering_file(home.path())).starts_with(FRONTMATTER));
}

#[test]
fn install_steering_file_contains_managed_marker_and_stub() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_kiro(home.path());

    let text = read_text(&steering_file(home.path()));
    let after_frontmatter = text.strip_prefix(FRONTMATTER).expect("frontmatter first");
    assert!(after_frontmatter.starts_with(&format!("{MANAGED_MARKER_LINE}\n\n")));
    assert!(text.contains("# Engineering conventions (kb)"));
    assert!(text.contains(INDEX_SKILL));
    assert!(!text.contains("{{"));
    assert!(text.ends_with('\n'));
}

#[test]
fn install_creates_kiro_skills_with_markers() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_kiro(home.path());

    let index_skill = skills_dir(home.path()).join(INDEX_SKILL);
    assert!(index_skill.join(SKILL_MARKER_FILE).is_file());
    assert!(index_skill.join("SKILL.md").is_file());
    assert!(
        index_skill
            .join("references")
            .join("standards")
            .join("testing.md")
            .is_file()
    );
    for entry in fs::read_dir(skills_dir(home.path())).expect("kiro skills dir") {
        let skill = entry.expect("directory entry").path();
        assert!(
            skill.join(SKILL_MARKER_FILE).is_file(),
            "missing marker in {}",
            skill.display()
        );
    }
}

#[test]
fn install_global_writes_under_home_dot_kiro() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "kiro", "--project-dir"])
        .arg(project.path())
        .assert()
        .success();

    assert!(steering_file(home.path()).is_file());
    assert!(!kiro_dir(project.path()).exists());
    assert!(!home.path().join(".claude").exists());
}

#[test]
fn install_project_writes_under_project_dot_kiro() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "kiro", "--scope", "project"])
        .arg("--project-dir")
        .arg(project.path())
        .assert()
        .success();

    assert!(steering_file(project.path()).is_file());
    assert!(skills_dir(project.path()).join(INDEX_SKILL).is_dir());
    assert!(!kiro_dir(home.path()).exists());
}

#[test]
fn install_twice_produces_same_tree() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_kiro(home.path());
    let after_first_install = snapshot_tree(home.path());
    assert!(!after_first_install.is_empty());

    install_kiro(home.path());

    assert_eq!(snapshot_tree(home.path()), after_first_install);
}

#[test]
fn install_does_not_overwrite_unmanaged_kb_md_and_reports_note() {
    let home = TempDir::new().expect("HOME temporary directory");
    let steering = steering_file(home.path());
    fs::create_dir_all(steering.parent().expect("parent directory")).expect("create steering");
    fs::write(&steering, FOREIGN_STEERING).expect("write foreign kb.md");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "kiro"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "note: skipped {}",
            steering.display()
        )));

    assert_eq!(read_text(&steering), FOREIGN_STEERING);
}

#[test]
fn install_rewrites_managed_kb_md() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_kiro(home.path());
    let steering = steering_file(home.path());
    let installed = read_text(&steering);
    fs::write(&steering, installed.replace(INDEX_SKILL, "outdated-skill")).expect("outdate");

    install_kiro(home.path());

    assert_eq!(read_text(&steering), installed);
}

#[test]
fn install_all_creates_claude_and_kiro_files() {
    let home = TempDir::new().expect("HOME temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "all"])
        .assert()
        .success();

    assert!(home.path().join(".claude").join("CLAUDE.md").is_file());
    assert!(
        home.path()
            .join(".claude")
            .join("skills")
            .join(INDEX_SKILL)
            .is_dir()
    );
    assert!(steering_file(home.path()).is_file());
    assert!(skills_dir(home.path()).join(INDEX_SKILL).is_dir());
}

#[test]
fn install_prints_note_about_custom_agents() {
    let home = TempDir::new().expect("HOME temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "kiro"])
        .assert()
        .success()
        .stdout(predicate::str::contains("file://.kiro/steering/**/*.md"))
        .stdout(predicate::str::contains("skill://.kiro/skills/**/SKILL.md"));
}

#[test]
fn dry_run_all_writes_nothing() {
    let home = TempDir::new().expect("HOME temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "all", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "write {}",
            steering_file(home.path()).display()
        )))
        .stdout(predicate::str::contains("skill://.kiro/skills/**/SKILL.md"));

    assert_eq!(fs::read_dir(home.path()).expect("HOME").count(), 0);
}
