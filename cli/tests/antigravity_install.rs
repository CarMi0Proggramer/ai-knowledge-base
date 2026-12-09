mod support;

use kb::context::instruction_path_text;
use predicates::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

const FRONTMATTER: &str = "---\ntrigger: always_on\ndescription: \"Personal engineering conventions and knowledge base index (kb).\"\n---\n";
const MANAGED_MARKER_LINE: &str = "<!-- kb:managed -->";
const SKILL_MARKER_FILE: &str = ".kb-managed";
const INDEX_SKILL: &str = "kb-good-practices";
const FOREIGN_RULE: &str = "---\ntrigger: always_on\n---\n# My own kb rule\n";
const ANTIGRAVITY_RULE_MAX_BYTES: usize = 24_000;

fn global_config_dir(home: &Path) -> PathBuf {
    home.join(".gemini").join("config")
}

fn project_agents_dir(project: &Path) -> PathBuf {
    project.join(".agents")
}

fn rule_file(agent_dir: &Path) -> PathBuf {
    agent_dir.join("rules").join("kb.md")
}

fn skills_dir(agent_dir: &Path) -> PathBuf {
    agent_dir.join("skills")
}

fn install_antigravity(home: &Path) {
    kb_command_with_home(home)
        .args(["install", "--agent", "antigravity"])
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

fn absolute_paths_in(content: &str, root: &Path) -> Vec<PathBuf> {
    let root_prefix = instruction_path_text(root);
    content
        .match_indices(&root_prefix)
        .map(|(start, _)| {
            let rest = &content[start..];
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
fn install_creates_rule_file_with_always_on_frontmatter_and_marker() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_antigravity(home.path());

    let rule = rule_file(&global_config_dir(home.path()));
    let text = read_text(&rule);
    let after_frontmatter = text.strip_prefix(FRONTMATTER).expect("frontmatter first");
    assert!(after_frontmatter.starts_with(&format!("{MANAGED_MARKER_LINE}\n\n")));
    assert!(text.contains("# Engineering conventions (kb)"));
    assert!(text.contains(INDEX_SKILL));
    assert!(!text.contains("{{"));
    assert!(text.ends_with('\n'));
    assert!(
        text.len() < ANTIGRAVITY_RULE_MAX_BYTES,
        "rule file should stay well below Antigravity's 24 KB limit"
    );
}

#[test]
fn every_path_in_installed_rule_exists() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_antigravity(home.path());

    let text = read_text(&rule_file(&global_config_dir(home.path())));
    let paths = absolute_paths_in(&text, home.path());
    assert!(
        paths.len() > 5,
        "expected the table and guide paths, got {paths:?}"
    );
    for path in paths {
        assert!(path.is_file(), "missing {}", path.display());
    }
}

#[test]
fn install_creates_skills_with_markers_under_global_config() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_antigravity(home.path());

    let global_skills = skills_dir(&global_config_dir(home.path()));
    let index_skill = global_skills.join(INDEX_SKILL);
    assert!(index_skill.join(SKILL_MARKER_FILE).is_file());
    assert!(index_skill.join("SKILL.md").is_file());
    assert!(
        index_skill
            .join("references")
            .join("standards")
            .join("testing.md")
            .is_file()
    );
    for entry in fs::read_dir(&global_skills).expect("antigravity skills dir") {
        let skill = entry.expect("directory entry").path();
        assert!(
            skill.join(SKILL_MARKER_FILE).is_file(),
            "missing marker in {}",
            skill.display()
        );
    }
}

#[test]
fn install_project_writes_under_dot_agents_with_relative_references() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project temporary directory");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "antigravity", "--scope", "project"])
        .arg("--project-dir")
        .arg(project.path())
        .assert()
        .success();

    let agents_dir = project_agents_dir(project.path());
    let rule_text = read_text(&rule_file(&agents_dir));
    assert!(rule_text.contains(".agents/skills/kb-good-practices/references/"));
    assert!(!rule_text.contains(&instruction_path_text(project.path())));
    assert!(skills_dir(&agents_dir).join(INDEX_SKILL).is_dir());
    assert!(!home.path().join(".gemini").exists());
}

#[test]
fn install_twice_produces_same_tree_and_reports_nothing_to_change() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_antigravity(home.path());
    let after_first_install = snapshot_tree(home.path());
    assert!(!after_first_install.is_empty());

    kb_command_with_home(home.path())
        .args(["install", "--agent", "antigravity"])
        .assert()
        .success()
        .stdout(predicate::str::contains("nothing to change"));

    assert_eq!(snapshot_tree(home.path()), after_first_install);
}

#[test]
fn install_and_uninstall_preserve_unmanaged_rule_file() {
    let home = TempDir::new().expect("HOME temporary directory");
    let rule = rule_file(&global_config_dir(home.path()));
    fs::create_dir_all(rule.parent().expect("parent directory")).expect("create rules dir");
    fs::write(&rule, FOREIGN_RULE).expect("write foreign kb.md");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "antigravity"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "note: skipped {}",
            rule.display()
        )));
    assert_eq!(read_text(&rule), FOREIGN_RULE);

    kb_command_with_home(home.path())
        .args(["uninstall", "--agent", "antigravity"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "note: kept {}",
            rule.display()
        )));
    assert_eq!(read_text(&rule), FOREIGN_RULE);
}

#[test]
fn install_rewrites_managed_outdated_rule_file() {
    let home = TempDir::new().expect("HOME temporary directory");
    install_antigravity(home.path());
    let rule = rule_file(&global_config_dir(home.path()));
    let installed = read_text(&rule);
    fs::write(&rule, installed.replace(INDEX_SKILL, "outdated-skill")).expect("outdate rule");

    install_antigravity(home.path());

    assert_eq!(read_text(&rule), installed);
}

#[test]
fn uninstall_keeps_existing_non_kb_gemini_files() {
    let home = TempDir::new().expect("HOME temporary directory");
    let settings = home.path().join(".gemini").join("settings.json");
    let config_json = global_config_dir(home.path()).join("config.json");
    fs::create_dir_all(config_json.parent().expect("config dir")).expect("create config dir");
    fs::write(&settings, "{\"theme\":\"dark\"}\n").expect("write settings");
    fs::write(&config_json, "{}\n").expect("write config.json");

    install_antigravity(home.path());
    kb_command_with_home(home.path())
        .args(["uninstall", "--agent", "antigravity"])
        .assert()
        .success();

    assert_eq!(read_text(&settings), "{\"theme\":\"dark\"}\n");
    assert_eq!(read_text(&config_json), "{}\n");
    assert!(!rule_file(&global_config_dir(home.path())).exists());
    assert!(!skills_dir(&global_config_dir(home.path())).exists());
}

#[test]
fn multi_agent_flag_installs_only_selected_agents_without_duplicates() {
    let home = TempDir::new().expect("HOME temporary directory");

    kb_command_with_home(home.path())
        .args([
            "install",
            "--agent",
            "antigravity,claude",
            "--agent",
            "antigravity",
        ])
        .assert()
        .success();

    assert!(home.path().join(".claude").join("CLAUDE.md").is_file());
    assert!(rule_file(&global_config_dir(home.path())).is_file());
    assert!(!home.path().join(".kiro").exists());
}

#[test]
fn adversarial_non_utf8_and_inline_marker_rules_are_treated_as_foreign() {
    for payload in [
        vec![0xff, 0xfe, 0x00],
        format!("prefix {MANAGED_MARKER_LINE}\n").into_bytes(),
    ] {
        let home = TempDir::new().expect("HOME temporary directory");
        let rule = rule_file(&global_config_dir(home.path()));
        fs::create_dir_all(rule.parent().expect("parent directory")).expect("create rules dir");
        fs::write(&rule, &payload).expect("write adversarial rule");

        kb_command_with_home(home.path())
            .args(["install", "--agent", "antigravity"])
            .assert()
            .success()
            .stdout(predicate::str::contains("note: skipped"));

        assert_eq!(fs::read(&rule).expect("read rule"), payload);
    }
}

#[cfg(unix)]
#[test]
fn adversarial_symlinked_rule_file_is_not_overwritten_or_deleted_and_fails_doctor() {
    let home = TempDir::new().expect("HOME temporary directory");
    let outside = TempDir::new().expect("outside directory");
    let target = outside.path().join("external.md");
    let target_body = format!("{FRONTMATTER}{MANAGED_MARKER_LINE}\n\n# External\n");
    fs::write(&target, &target_body).expect("write external target");

    let rule = rule_file(&global_config_dir(home.path()));
    fs::create_dir_all(rule.parent().expect("rules dir")).expect("create rules dir");
    std::os::unix::fs::symlink(&target, &rule).expect("create symlink");

    kb_command_with_home(home.path())
        .args(["install", "--agent", "antigravity"])
        .assert()
        .success()
        .stdout(predicate::str::contains("note: skipped"));
    assert_eq!(read_text(&target), target_body);

    kb_command_with_home(home.path())
        .args(["doctor", "--agent", "antigravity"])
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "symbolic link is not managed by kb",
        ));

    kb_command_with_home(home.path())
        .args(["uninstall", "--agent", "antigravity"])
        .assert()
        .success()
        .stdout(predicate::str::contains("note: kept"));
    assert!(target.is_file());
    assert!(fs::symlink_metadata(&rule).is_ok());
}
