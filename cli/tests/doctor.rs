mod support;

use predicates::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use support::kb_command_with_home;
use tempfile::TempDir;

const INDEX_SKILL: &str = "kb-good-practices";
const SKILL_MARKER_FILE: &str = ".kb-managed";
const KB_BLOCK: &str = "<!-- kb:start -->\nduplicate\n<!-- kb:end -->\n";

fn run_kb(home: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    kb_command_with_home(home).args(args).assert()
}

fn installed_home(agent: &str) -> TempDir {
    let home = TempDir::new().expect("HOME temporary directory");
    run_kb(home.path(), &["install", "--agent", agent]).success();
    home
}

fn claude_skill(home: &Path, name: &str) -> PathBuf {
    home.join(".claude").join("skills").join(name)
}

fn fail_line(path_fragment: &str) -> predicates::str::RegexPredicate {
    let pattern = format!(r"(?m)^\[FAIL\] +\w+ +\S*{} ", regex_escape(path_fragment));
    predicate::str::is_match(pattern).expect("valid regex")
}

fn regex_escape(text: &str) -> String {
    text.chars()
        .flat_map(|character| {
            let needs_escape = r"\.+*?()|[]{}^$".contains(character);
            needs_escape.then_some('\\').into_iter().chain([character])
        })
        .collect()
}

type TreeSnapshot = BTreeMap<PathBuf, (Option<Vec<u8>>, SystemTime)>;

fn snapshot(root: &Path) -> TreeSnapshot {
    let mut entries = TreeSnapshot::new();
    collect_entries(root, &mut entries);
    entries
}

fn collect_entries(directory: &Path, entries: &mut TreeSnapshot) {
    for entry in fs::read_dir(directory).expect("readable directory") {
        let path = entry.expect("directory entry").path();
        let metadata = fs::symlink_metadata(&path).expect("metadata");
        let modified = metadata.modified().expect("modification time");
        if metadata.is_dir() {
            entries.insert(path.clone(), (None, modified));
            collect_entries(&path, entries);
        } else {
            let bytes = fs::read(&path).ok();
            entries.insert(path, (bytes, modified));
        }
    }
}

#[test]
fn doctor_reports_ok_after_install() {
    let home = installed_home("all");

    run_kb(home.path(), &["doctor"])
        .success()
        .stdout(predicate::str::is_match(r"(?m)^\[OK\]   claude       ").expect("regex"))
        .stdout(predicate::str::is_match(r"(?m)^\[OK\]   kiro         ").expect("regex"))
        .stdout(predicate::str::is_match(r"(?m)^\[OK\]   antigravity  ").expect("regex"))
        .stdout(predicate::str::contains("[WARN]").not())
        .stdout(predicate::str::contains("[FAIL]").not())
        .stdout(predicate::str::is_match(r"(?m)^total: \d+ OK, 0 WARN, 0 FAIL$").expect("regex"));
}

#[test]
fn doctor_reports_fail_when_nothing_installed() {
    let home = TempDir::new().expect("HOME temporary directory");

    run_kb(home.path(), &["doctor"])
        .failure()
        .stdout(predicate::str::contains("not installed: run `kb install`"))
        .stdout(predicate::str::contains("total: 0 OK, 0 WARN, 3 FAIL"));
}

#[test]
fn doctor_fails_when_skill_folder_is_missing() {
    let home = installed_home("claude");
    fs::remove_dir_all(claude_skill(home.path(), "kb-code-review")).expect("remove skill");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .failure()
        .stdout(fail_line("kb-code-review"));
}

#[test]
fn doctor_fails_when_skill_marker_is_missing() {
    let home = installed_home("claude");
    let skill = claude_skill(home.path(), "kb-code-review");
    fs::remove_file(skill.join(SKILL_MARKER_FILE)).expect("remove marker");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .failure()
        .stdout(fail_line("kb-code-review"))
        .stdout(predicate::str::contains(SKILL_MARKER_FILE));
}

#[test]
fn doctor_fails_on_duplicate_block_in_claude_md() {
    let home = installed_home("claude");
    let claude_md = home.path().join(".claude").join("CLAUDE.md");
    let mut text = fs::read_to_string(&claude_md).expect("read CLAUDE.md");
    text.push_str(KB_BLOCK);
    fs::write(&claude_md, text).expect("write CLAUDE.md");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .failure()
        .stdout(fail_line("CLAUDE.md"))
        .stdout(predicate::str::contains("more than one kb block"));
}

#[test]
fn doctor_fails_when_kb_md_lacks_managed_marker() {
    let home = installed_home("kiro");
    let steering = home.path().join(".kiro").join("steering").join("kb.md");
    let text = fs::read_to_string(&steering).expect("read steering");
    fs::write(&steering, text.replace("<!-- kb:managed -->\n", "")).expect("write steering");

    run_kb(home.path(), &["doctor", "--agent", "kiro"])
        .failure()
        .stdout(fail_line("kb.md"))
        .stdout(predicate::str::contains("<!-- kb:managed -->"));
}

#[test]
fn doctor_fails_when_antigravity_rule_lacks_always_on_frontmatter() {
    let home = installed_home("antigravity");
    let rule = home
        .path()
        .join(".gemini")
        .join("config")
        .join("rules")
        .join("kb.md");
    let text = fs::read_to_string(&rule).expect("read rule");
    fs::write(&rule, text.replace("trigger: always_on", "trigger: manual")).expect("write rule");

    run_kb(home.path(), &["doctor", "--agent", "antigravity"])
        .failure()
        .stdout(fail_line("kb.md"))
        .stdout(predicate::str::contains("trigger: always_on"));
}

#[test]
fn doctor_warns_when_installed_content_differs_from_embedded() {
    let home = installed_home("claude");
    let extra_file = claude_skill(home.path(), "kb-code-review").join("notes.md");
    fs::write(extra_file, "local edit\n").expect("write extra file");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .success()
        .stdout(
            predicate::str::is_match(r"(?m)^\[WARN\] claude  \S*kb-code-review ").expect("regex"),
        )
        .stdout(predicate::str::contains("reinstall with `kb install`"))
        .stdout(predicate::str::contains("[FAIL]").not());
}

#[test]
fn doctor_fails_on_unreplaced_placeholder() {
    let home = installed_home("claude");
    let skill_file = claude_skill(home.path(), INDEX_SKILL).join("SKILL.md");
    let mut text = fs::read_to_string(&skill_file).expect("read SKILL.md");
    text.push_str("\nSee {{KB_REFERENCES}}\n");
    fs::write(&skill_file, text).expect("write SKILL.md");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .failure()
        .stdout(fail_line("SKILL.md"))
        .stdout(predicate::str::contains("{{KB_REFERENCES}}"));
}

#[test]
fn doctor_fails_on_unreplaced_placeholder_in_stub_block() {
    let home = installed_home("claude");
    let claude_md = home.path().join(".claude").join("CLAUDE.md");
    let text = fs::read_to_string(&claude_md).expect("read CLAUDE.md");
    let broken = text.replace("<!-- kb:end -->", "{{KB_TECH_GUIDES}}\n<!-- kb:end -->");
    fs::write(&claude_md, broken).expect("write CLAUDE.md");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .failure()
        .stdout(fail_line("CLAUDE.md"))
        .stdout(predicate::str::contains("{{KB_TECH_GUIDES}}"));
}

#[cfg(unix)]
#[test]
fn doctor_fails_on_broken_symlink_in_skill_folder() {
    let home = installed_home("claude");
    let link = claude_skill(home.path(), "kb-code-review").join("dangling.md");
    std::os::unix::fs::symlink(home.path().join("missing-target.md"), &link)
        .expect("create symlink");

    run_kb(home.path(), &["doctor", "--agent", "claude"])
        .failure()
        .stdout(fail_line("dangling.md"))
        .stdout(predicate::str::contains("broken symbolic link"));
}

#[test]
fn doctor_does_not_modify_anything() {
    let home = installed_home("all");
    let claude_md = home.path().join(".claude").join("CLAUDE.md");
    let text = fs::read_to_string(&claude_md).expect("read CLAUDE.md");
    fs::write(&claude_md, format!("{text}{KB_BLOCK}")).expect("write CLAUDE.md");
    fs::remove_dir_all(claude_skill(home.path(), "kb-code-review")).expect("remove skill");
    let before = snapshot(home.path());

    run_kb(home.path(), &["doctor"]).failure();

    assert_eq!(snapshot(home.path()), before);
}

#[test]
fn doctor_project_scope_checks_project_dirs() {
    let home = TempDir::new().expect("HOME temporary directory");
    let project = TempDir::new().expect("project directory");
    let project_args = |command: &str| {
        let mut command_line = kb_command_with_home(home.path());
        command_line
            .args([command, "--scope", "project", "--project-dir"])
            .arg(project.path());
        command_line
    };

    project_args("install").assert().success();

    project_args("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            project.path().join("CLAUDE.md").display().to_string(),
        ))
        .stdout(predicate::str::contains(
            project.path().join(".kiro").display().to_string(),
        ))
        .stdout(predicate::str::contains(
            project.path().join(".agents").display().to_string(),
        ));
    run_kb(home.path(), &["doctor"])
        .failure()
        .stdout(predicate::str::contains("not installed"));
}

#[test]
fn doctor_agent_filter_only_checks_that_agent() {
    let home = installed_home("kiro");

    run_kb(home.path(), &["doctor", "--agent", "kiro"])
        .success()
        .stdout(predicate::str::contains(" claude ").not());
}
