use kb::executor::{ApplyReport, apply};
use kb::plan::{Action, Plan};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

const RENDERED_BLOCK: &str = "<!-- kb:start -->\nkb managed instructions\n<!-- kb:end -->\n";

fn plan_of(action: Action) -> Plan {
    let mut plan = Plan::new();
    plan.push(action);
    plan
}

fn remove_file(path: &Path) -> Action {
    Action::RemoveFile {
        path: path.to_path_buf(),
    }
}

fn remove_dir_if_empty(path: &Path) -> Action {
    Action::RemoveDirIfEmpty {
        path: path.to_path_buf(),
    }
}

#[test]
fn remove_file_action_deletes_only_that_file() {
    let root = TempDir::new().expect("temporary workspace");
    let target = root.path().join("kb.md");
    let neighbour = root.path().join("other.md");
    fs::write(&target, "managed").expect("seed target");
    fs::write(&neighbour, "mine").expect("seed neighbour");
    let action = remove_file(&target);

    let report = apply(&plan_of(action.clone())).expect("plan should apply");

    assert!(!target.exists());
    assert_eq!(fs::read_to_string(&neighbour).expect("kept"), "mine");
    assert_eq!(report.applied, vec![action.to_string()]);
}

#[test]
fn remove_file_on_missing_file_is_a_no_op() {
    let root = TempDir::new().expect("temporary workspace");
    let report =
        apply(&plan_of(remove_file(&root.path().join("missing.md")))).expect("plan should apply");
    assert_eq!(report, ApplyReport::default());
}

#[test]
fn remove_dir_if_empty_deletes_empty_dir() {
    let root = TempDir::new().expect("temporary workspace");
    let directory = root.path().join("skills");
    fs::create_dir(&directory).expect("create directory");
    let action = remove_dir_if_empty(&directory);

    let report = apply(&plan_of(action.clone())).expect("plan should apply");

    assert!(!directory.exists());
    assert_eq!(report.applied, vec![action.to_string()]);
}

#[test]
fn remove_dir_if_empty_keeps_non_empty_dir() {
    let root = TempDir::new().expect("temporary workspace");
    let directory = root.path().join(".claude");
    fs::create_dir(&directory).expect("create directory");
    fs::write(directory.join("settings.json"), "{}").expect("seed file");

    let report = apply(&plan_of(remove_dir_if_empty(&directory))).expect("plan should apply");

    assert!(directory.join("settings.json").exists());
    assert_eq!(report, ApplyReport::default());
}

#[test]
fn remove_dir_if_empty_on_missing_dir_is_a_no_op() {
    let root = TempDir::new().expect("temporary workspace");
    let report = apply(&plan_of(remove_dir_if_empty(&root.path().join("missing"))))
        .expect("plan should apply");
    assert_eq!(report, ApplyReport::default());
}

#[test]
fn remove_block_skips_backup_when_file_held_only_the_block() {
    let root = TempDir::new().expect("temporary workspace");
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, format!("\n{RENDERED_BLOCK}")).expect("seed file");

    let report = apply(&plan_of(Action::RemoveBlock {
        path: target.clone(),
    }))
    .expect("plan should apply");

    assert!(!target.exists());
    assert!(!root.path().join("CLAUDE.md.kb-bak").exists());
    assert!(report.backups_created.is_empty());
}

#[test]
fn remove_file_without_file_name_is_rejected_before_any_change() {
    let root = TempDir::new().expect("temporary workspace");
    let kept = root.path().join("kept.md");
    fs::write(&kept, "mine").expect("seed file");
    let mut plan = plan_of(remove_file(&kept));
    plan.push(remove_file(&root.path().join("..")));

    assert!(apply(&plan).is_err());
    assert!(kept.exists());
}
