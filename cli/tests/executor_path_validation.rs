use kb::error::ExecutorError;
use kb::executor::apply;
use kb::plan::{Action, Plan, PlannedFile};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const BLOCK_BODY: &str = "kb managed instructions";
const ORIGINAL_USER_TEXT: &str = "# My rules\n\nKeep it simple.\n";

fn workspace() -> TempDir {
    TempDir::new().expect("temporary workspace")
}

fn plan_of(actions: Vec<Action>) -> Plan {
    let mut plan = Plan::new();
    for action in actions {
        plan.push(action);
    }
    plan
}

fn snapshot_tree(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut entries = Vec::new();
    collect_tree(root, root, &mut entries);
    entries.sort();
    entries
}

fn collect_tree(root: &Path, directory: &Path, entries: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
    for entry in fs::read_dir(directory).expect("directory should be readable") {
        let entry_path = entry.expect("directory entry").path();
        let relative_path = entry_path
            .strip_prefix(root)
            .expect("entry inside root")
            .to_path_buf();
        if entry_path.is_dir() {
            entries.push((relative_path, None));
            collect_tree(root, &entry_path, entries);
        } else {
            let bytes = fs::read(&entry_path).expect("file should be readable");
            entries.push((relative_path, Some(bytes)));
        }
    }
}

fn assert_rejected_without_file_name(plan: &Plan, expected_path: &Path) {
    match apply(plan) {
        Err(ExecutorError::PathHasNoFileName { path }) => assert_eq!(path, expected_path),
        other => panic!("expected PathHasNoFileName for {expected_path:?}, got {other:?}"),
    }
}

fn seed_existing_directory(root: &Path) -> PathBuf {
    let existing_directory = root.join("existing_dir");
    fs::create_dir(&existing_directory).expect("seed directory");
    fs::write(existing_directory.join("AGENTS.md"), ORIGINAL_USER_TEXT).expect("seed file");
    existing_directory
}

#[test]
fn write_file_to_path_ending_in_parent_component_is_rejected_without_touching_disk() {
    let root = workspace();
    let target = root.path().join("missing").join("..");
    let plan = plan_of(vec![Action::WriteFile {
        path: target.clone(),
        contents: b"data".to_vec(),
    }]);

    assert_rejected_without_file_name(&plan, &target);
    assert!(snapshot_tree(root.path()).is_empty());
}

#[test]
fn upsert_block_to_existing_directory_parent_component_is_rejected_without_touching_disk() {
    let root = workspace();
    let existing_directory = seed_existing_directory(root.path());
    let seeded_tree = snapshot_tree(root.path());
    let target = existing_directory.join("..");
    let plan = plan_of(vec![Action::UpsertBlock {
        path: target.clone(),
        body: BLOCK_BODY.to_owned(),
    }]);

    assert_rejected_without_file_name(&plan, &target);
    assert_eq!(snapshot_tree(root.path()), seeded_tree);
}

#[test]
fn remove_block_from_existing_directory_parent_component_is_rejected_without_touching_disk() {
    let root = workspace();
    let existing_directory = seed_existing_directory(root.path());
    let seeded_tree = snapshot_tree(root.path());
    let target = existing_directory.join("..");
    let plan = plan_of(vec![Action::RemoveBlock {
        path: target.clone(),
    }]);

    assert_rejected_without_file_name(&plan, &target);
    assert_eq!(snapshot_tree(root.path()), seeded_tree);
}

#[test]
fn remove_block_from_missing_directory_parent_component_is_rejected() {
    let root = workspace();
    let target = root.path().join("missing").join("..");
    let plan = plan_of(vec![Action::RemoveBlock {
        path: target.clone(),
    }]);

    assert_rejected_without_file_name(&plan, &target);
    assert!(snapshot_tree(root.path()).is_empty());
}

#[test]
fn copy_dir_entry_resolving_to_current_directory_is_rejected_without_touching_disk() {
    let root = workspace();
    let destination = root.path().join("skills").join("kb-example");
    let plan = plan_of(vec![Action::CopyDir {
        from_files: vec![
            PlannedFile {
                relative_path: PathBuf::from("SKILL.md"),
                bytes: b"skill".to_vec(),
            },
            PlannedFile {
                relative_path: PathBuf::from("."),
                bytes: b"nameless".to_vec(),
            },
        ],
        to: destination.clone(),
    }]);

    assert_rejected_without_file_name(&plan, &destination.join("."));
    assert!(snapshot_tree(root.path()).is_empty());
}

#[test]
fn valid_write_before_nameless_target_is_not_applied() {
    let root = workspace();
    let existing_directory = seed_existing_directory(root.path());
    let seeded_tree = snapshot_tree(root.path());
    let nameless_target = root.path().join("missing").join("..");
    let plan = plan_of(vec![
        Action::WriteFile {
            path: existing_directory.join("manifest.json"),
            contents: b"{\"version\":1}".to_vec(),
        },
        Action::WriteFile {
            path: nameless_target.clone(),
            contents: b"data".to_vec(),
        },
    ]);

    assert_rejected_without_file_name(&plan, &nameless_target);
    assert_eq!(snapshot_tree(root.path()), seeded_tree);
}
