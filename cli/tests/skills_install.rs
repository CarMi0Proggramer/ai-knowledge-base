mod support;

use kb::context::instruction_path_text;
use predicates::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

const MARKER_FILE: &str = ".kb-managed";
const INDEX_SKILL: &str = "kb-good-practices";
const INSTALLED_SKILLS: [&str; 6] = [
    "kb-code-review",
    "kb-good-practices",
    "kb-new-feature",
    "kb-pattern-advisor",
    "ponytail",
    "security-audit",
];

type FileTree = BTreeMap<PathBuf, Vec<u8>>;

fn skills_dir(home: &Path) -> PathBuf {
    home.join(".claude").join("skills")
}

fn references_dir(home: &Path) -> PathBuf {
    skills_dir(home).join(INDEX_SKILL).join("references")
}

fn repo_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(name)
}

fn install_claude(home: &Path) {
    kb_command_with_home(home)
        .args(["install", "--agent", "claude"])
        .assert()
        .success();
}

fn read_tree(root: &Path) -> FileTree {
    let mut tree = FileTree::new();
    collect_tree(root, root, &mut tree);
    tree
}

fn collect_tree(root: &Path, directory: &Path, tree: &mut FileTree) {
    for entry in fs::read_dir(directory).expect("directory should be readable") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            collect_tree(root, &path, tree);
        } else {
            let relative_path = path.strip_prefix(root).expect("inside root").to_owned();
            tree.insert(relative_path, fs::read(&path).expect("readable file"));
        }
    }
}

#[test]
fn install_creates_each_skill_folder_with_marker() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    for skill in INSTALLED_SKILLS {
        let marker = skills_dir(home.path()).join(skill).join(MARKER_FILE);
        assert!(marker.is_file(), "missing {}", marker.display());
        assert!(fs::read(&marker).expect("marker").is_empty());
    }
}

#[test]
fn install_flattens_vendor_skill_to_top_level() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    let skills = skills_dir(home.path());
    assert!(skills.join("ponytail").join("SKILL.md").is_file());
    assert!(skills.join("security-audit").join("SKILL.md").is_file());
    assert!(skills.join("kb-new-feature").join("SKILL.md").is_file());
    assert!(!skills.join("vendor").exists());
}

#[test]
fn install_fills_references_from_knowledge() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    let installed = read_tree(&references_dir(home.path()));
    let mut expected = read_tree(&repo_dir("knowledge"));
    expected.retain(|relative_path, _| !relative_path.starts_with("projects"));
    assert_eq!(installed, expected);
    assert!(installed.contains_key(Path::new("standards/testing.md")));
}

#[test]
fn install_excludes_projects_from_references() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    assert!(!references_dir(home.path()).join("projects").exists());
}

#[test]
fn reinstall_does_not_fail_and_leaves_same_tree() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());
    let after_first_install = read_tree(&skills_dir(home.path()));

    install_claude(home.path());

    assert_eq!(read_tree(&skills_dir(home.path())), after_first_install);
}

#[test]
fn reinstall_removes_obsolete_files_in_managed_folder() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());
    let obsolete_file = skills_dir(home.path())
        .join("kb-new-feature")
        .join("obsolete.md");
    fs::write(&obsolete_file, "left by an older version").expect("write obsolete file");

    install_claude(home.path());

    assert!(!obsolete_file.exists());
    assert!(
        skills_dir(home.path())
            .join("kb-new-feature")
            .join("SKILL.md")
            .is_file()
    );
}

#[test]
fn install_skips_folder_without_marker_and_reports_note() {
    let home = TempDir::new().expect("HOME temporary directory");
    let foreign_skill = skills_dir(home.path()).join("kb-new-feature");
    fs::create_dir_all(&foreign_skill).expect("create foreign skill");
    fs::write(foreign_skill.join("SKILL.md"), "mine").expect("write foreign SKILL.md");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "note: skipped {}",
            foreign_skill.display()
        )));

    assert_eq!(read_tree(&foreign_skill).len(), 1);
    assert_eq!(
        fs::read_to_string(foreign_skill.join("SKILL.md")).expect("foreign SKILL.md"),
        "mine"
    );
    assert!(
        skills_dir(home.path())
            .join("kb-code-review")
            .join(MARKER_FILE)
            .is_file()
    );
}

#[test]
fn placeholder_is_replaced_with_absolute_references_path() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    for skill in INSTALLED_SKILLS {
        let skill_file = skills_dir(home.path()).join(skill).join("SKILL.md");
        let text = fs::read_to_string(&skill_file).expect("installed SKILL.md");
        assert!(
            !text.contains("{{KB_REFERENCES}}"),
            "{}",
            skill_file.display()
        );
    }

    let index_text = fs::read_to_string(skills_dir(home.path()).join(INDEX_SKILL).join("SKILL.md"))
        .expect("installed index skill");
    let references = instruction_path_text(&references_dir(home.path()));
    assert!(index_text.contains(&format!("{references}/standards/testing.md")));
}

#[test]
fn vendor_skill_files_are_byte_identical_to_source() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_claude(home.path());

    for vendor_skill in ["ponytail", "security-audit"] {
        let mut installed = read_tree(&skills_dir(home.path()).join(vendor_skill));
        installed.remove(Path::new(MARKER_FILE));
        let source = read_tree(&repo_dir("skills").join("vendor").join(vendor_skill));
        assert_eq!(installed, source);
    }
}

#[test]
fn project_scope_writes_references_relative_to_project_dir() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project temporary directory");
    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude", "--scope", "project"])
        .arg("--project-dir")
        .arg(project.path())
        .assert()
        .success();

    let relative_references = ".claude/skills/kb-good-practices/references";
    let index_skill = project.path().join(".claude/skills").join(INDEX_SKILL);
    let written_files = [
        index_skill.join("SKILL.md"),
        project.path().join("CLAUDE.md"),
    ];
    for written_file in written_files {
        let text = fs::read_to_string(&written_file).expect("installed file");
        let project_prefix = instruction_path_text(project.path());
        assert!(
            !text.contains(&project_prefix),
            "{}",
            written_file.display()
        );
        assert!(text.contains(&format!("`{relative_references}/standards/testing.md`")));
    }
    let guide = format!("{relative_references}/technology-guides/languages/rust.md");
    assert!(project.path().join(&guide).is_file());
}
