mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

type TreeSnapshot = BTreeSet<(PathBuf, Option<Vec<u8>>)>;

const USER_CLAUDE_MD: &str = "# My rules\n\nKeep this line exactly as it is.\n";
const BACKUP_SUFFIX: &str = ".kb-bak";
const SKILL_MARKER_FILE: &str = ".kb-managed";
const EMBEDDED_SKILL: &str = "kb-good-practices";
const NOT_INSTALLED_MESSAGE: &str = "not installed: run `kb install`";

#[derive(Clone, Copy)]
enum Scope {
    Global,
    Project,
}

struct Sandbox {
    home: TempDir,
    project: TempDir,
    scope: Scope,
}

impl Sandbox {
    fn new(scope: Scope) -> Self {
        Self {
            home: TempDir::new().expect("HOME temporary directory"),
            project: TempDir::new().expect("project temporary directory"),
            scope,
        }
    }

    fn install_root(&self) -> &Path {
        match self.scope {
            Scope::Global => self.home.path(),
            Scope::Project => self.project.path(),
        }
    }

    fn claude_md(&self) -> PathBuf {
        match self.scope {
            Scope::Global => self.home.path().join(".claude").join("CLAUDE.md"),
            Scope::Project => self.project.path().join("CLAUDE.md"),
        }
    }

    fn kb(&self, subcommand: &str, agent: &str) -> Command {
        let mut command = kb_command_with_home(self.home.path());
        command.args([subcommand, "--agent", agent]);
        if let Scope::Project = self.scope {
            command
                .args(["--scope", "project", "--project-dir"])
                .arg(self.project.path());
        }
        command
    }

    fn snapshot(&self) -> (TreeSnapshot, TreeSnapshot) {
        (snapshot(self.home.path()), snapshot(self.project.path()))
    }
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent directory")).expect("create parent");
    fs::write(path, contents).expect("write file");
}

fn snapshot(root: &Path) -> TreeSnapshot {
    let mut entries = BTreeSet::new();
    collect_entries(root, root, &mut entries);
    entries
}

fn collect_entries(root: &Path, directory: &Path, entries: &mut TreeSnapshot) {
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

fn without_backups(tree: TreeSnapshot) -> TreeSnapshot {
    tree.into_iter()
        .filter(|(path, _)| !path.to_string_lossy().ends_with(BACKUP_SUFFIX))
        .collect()
}

fn assert_full_flow(agent: &str, scope: Scope) {
    let sandbox = Sandbox::new(scope);
    write(&sandbox.claude_md(), USER_CLAUDE_MD);
    let (initial_home, initial_project) = sandbox.snapshot();

    sandbox.kb("install", agent).assert().success();
    sandbox.kb("doctor", agent).assert().success();
    let after_first_install = sandbox.snapshot();

    sandbox.kb("install", agent).assert().success();
    assert_eq!(
        sandbox.snapshot(),
        after_first_install,
        "install is idempotent"
    );

    sandbox.kb("uninstall", agent).assert().success();
    let (final_home, final_project) = sandbox.snapshot();

    assert_eq!(without_backups(final_home), initial_home);
    assert_eq!(without_backups(final_project), initial_project);
    let text = fs::read_to_string(sandbox.claude_md()).expect("CLAUDE.md kept");
    assert_eq!(text, USER_CLAUDE_MD);
}

#[test]
fn flow_claude_global() {
    assert_full_flow("claude", Scope::Global);
}

#[test]
fn flow_kiro_global() {
    assert_full_flow("kiro", Scope::Global);
}

#[test]
fn flow_antigravity_global() {
    assert_full_flow("antigravity", Scope::Global);
}

#[test]
fn flow_all_global() {
    assert_full_flow("all", Scope::Global);
}

#[test]
fn flow_claude_project() {
    assert_full_flow("claude", Scope::Project);
}

#[test]
fn flow_kiro_project() {
    assert_full_flow("kiro", Scope::Project);
}

#[test]
fn flow_antigravity_project() {
    assert_full_flow("antigravity", Scope::Project);
}

#[test]
fn flow_all_project() {
    assert_full_flow("all", Scope::Project);
}

#[test]
fn uninstall_keeps_user_skill_with_same_name() {
    for agent_dir in [".claude", ".kiro", ".gemini/config"] {
        let sandbox = Sandbox::new(Scope::Global);
        let user_skill = sandbox
            .install_root()
            .join(agent_dir)
            .join("skills")
            .join(EMBEDDED_SKILL);
        write(&user_skill.join("SKILL.md"), "# My own skill\n");
        let before = snapshot(&user_skill);

        sandbox.kb("install", "all").assert().success();
        sandbox.kb("uninstall", "all").assert().success();

        assert_eq!(snapshot(&user_skill), before);
        assert!(!user_skill.join(SKILL_MARKER_FILE).exists());
    }
}

#[test]
fn doctor_after_uninstall_fails_with_not_installed_message() {
    let sandbox = Sandbox::new(Scope::Global);

    sandbox.kb("install", "all").assert().success();
    sandbox.kb("uninstall", "all").assert().success();

    sandbox
        .kb("doctor", "all")
        .assert()
        .failure()
        .stdout(predicate::str::contains(NOT_INSTALLED_MESSAGE));
}
