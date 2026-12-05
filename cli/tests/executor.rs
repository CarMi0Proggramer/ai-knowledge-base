use kb::error::ExecutorError;
use kb::executor::{ApplyReport, apply};
use kb::plan::{Action, Plan, PlannedFile};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const BLOCK_BODY: &str = "kb managed instructions";
const RENDERED_BLOCK: &str = "<!-- kb:start -->\nkb managed instructions\n<!-- kb:end -->\n";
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

fn apply_ok(plan: &Plan) -> ApplyReport {
    apply(plan).expect("plan should apply")
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).expect("file should be readable as text")
}

fn backup_path(path: &Path) -> PathBuf {
    let mut file_name = path.file_name().expect("file name").to_os_string();
    file_name.push(".kb-bak");
    path.with_file_name(file_name)
}

fn sorted_entry_names(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .expect("directory should be readable")
        .map(|entry| {
            entry
                .expect("directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn upsert(path: &Path) -> Action {
    Action::UpsertBlock {
        path: path.to_path_buf(),
        body: BLOCK_BODY.to_owned(),
    }
}

fn remove_block(path: &Path) -> Action {
    Action::RemoveBlock {
        path: path.to_path_buf(),
    }
}

fn write_file(path: &Path, contents: &[u8]) -> Action {
    Action::WriteFile {
        path: path.to_path_buf(),
        contents: contents.to_vec(),
    }
}

fn copy_dir(to: &Path, files: &[(&str, &[u8])]) -> Action {
    Action::CopyDir {
        from_files: files
            .iter()
            .map(|(relative_path, bytes)| PlannedFile {
                relative_path: PathBuf::from(relative_path),
                bytes: bytes.to_vec(),
            })
            .collect(),
        to: to.to_path_buf(),
    }
}

#[test]
fn apply_empty_plan_reports_nothing() {
    assert_eq!(apply_ok(&Plan::new()), ApplyReport::default());
}

#[test]
fn apply_write_file_creates_parent_dirs_and_lists_action() {
    let root = workspace();
    let target = root.path().join("nested/deeper/manifest.json");
    let action = write_file(&target, b"{\"version\":1}");
    let report = apply_ok(&plan_of(vec![action.clone()]));

    assert_eq!(fs::read(&target).expect("written file"), b"{\"version\":1}");
    assert_eq!(report.applied, vec![action.to_string()]);
    assert!(report.backups_created.is_empty());
}

#[test]
fn apply_write_file_leaves_no_temporary_files_behind() {
    let root = workspace();
    let target = root.path().join("manifest.json");
    apply_ok(&plan_of(vec![write_file(&target, b"data")]));
    assert_eq!(sorted_entry_names(root.path()), vec!["manifest.json"]);
}

#[test]
fn apply_write_file_overwrites_existing_content_without_backup() {
    let root = workspace();
    let target = root.path().join("manifest.json");
    fs::write(&target, b"old").expect("seed file");
    let report = apply_ok(&plan_of(vec![write_file(&target, b"new")]));

    assert_eq!(fs::read(&target).expect("file"), b"new");
    assert!(report.backups_created.is_empty());
    assert_eq!(sorted_entry_names(root.path()), vec!["manifest.json"]);
}

#[test]
fn apply_write_file_with_identical_bytes_is_not_listed() {
    let root = workspace();
    let target = root.path().join("manifest.json");
    fs::write(&target, b"same").expect("seed file");
    let report = apply_ok(&plan_of(vec![write_file(&target, b"same")]));
    assert_eq!(report, ApplyReport::default());
}

#[test]
fn apply_copy_dir_writes_nested_files_under_destination() {
    let root = workspace();
    let destination = root.path().join("skills/kb-example");
    let action = copy_dir(
        &destination,
        &[
            ("SKILL.md", b"skill"),
            ("references/deep/guide.md", b"guide"),
        ],
    );
    let report = apply_ok(&plan_of(vec![action.clone()]));

    assert_eq!(
        fs::read(destination.join("SKILL.md")).expect("skill"),
        b"skill"
    );
    assert_eq!(
        fs::read(destination.join("references/deep/guide.md")).expect("guide"),
        b"guide"
    );
    assert_eq!(report.applied, vec![action.to_string()]);
}

#[test]
fn apply_copy_dir_with_all_files_identical_is_not_listed() {
    let root = workspace();
    let destination = root.path().join("kb-example");
    let action = copy_dir(&destination, &[("SKILL.md", b"skill")]);
    apply_ok(&plan_of(vec![action.clone()]));
    let second_report = apply_ok(&plan_of(vec![action]));
    assert_eq!(second_report, ApplyReport::default());
}

#[test]
fn apply_copy_dir_rejects_parent_traversal_before_writing_anything() {
    let root = workspace();
    let earlier_file = root.path().join("earlier.txt");
    let plan = plan_of(vec![
        write_file(&earlier_file, b"earlier"),
        copy_dir(&root.path().join("skill"), &[("../escape.md", b"evil")]),
    ]);

    let error = apply(&plan).expect_err("traversal must be rejected");
    assert!(matches!(error, ExecutorError::UnsafeRelativePath { .. }));
    assert!(sorted_entry_names(root.path()).is_empty());
}

#[test]
fn apply_copy_dir_rejects_absolute_relative_path_before_writing_anything() {
    let root = workspace();
    let absolute = root.path().join("absolute.md");
    let absolute_text = absolute.to_string_lossy().into_owned();
    let plan = plan_of(vec![
        write_file(&root.path().join("earlier.txt"), b"earlier"),
        copy_dir(
            &root.path().join("skill"),
            &[(absolute_text.as_str(), b"evil")],
        ),
    ]);

    let error = apply(&plan).expect_err("absolute path must be rejected");
    assert!(matches!(error, ExecutorError::UnsafeRelativePath { .. }));
    assert!(sorted_entry_names(root.path()).is_empty());
}

#[test]
fn apply_upsert_block_on_missing_file_creates_it_with_only_the_block() {
    let root = workspace();
    let target = root.path().join("agent/CLAUDE.md");
    let action = upsert(&target);
    let report = apply_ok(&plan_of(vec![action.clone()]));

    assert_eq!(read_text(&target), RENDERED_BLOCK);
    assert_eq!(report.applied, vec![action.to_string()]);
    assert!(report.backups_created.is_empty());
    assert!(!backup_path(&target).exists());
}

#[test]
fn apply_upsert_block_preserves_surrounding_text_and_creates_backup() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    let report = apply_ok(&plan_of(vec![upsert(&target)]));

    assert_eq!(
        read_text(&target),
        format!("{ORIGINAL_USER_TEXT}\n{RENDERED_BLOCK}")
    );
    assert_eq!(read_text(&backup_path(&target)), ORIGINAL_USER_TEXT);
    assert_eq!(report.backups_created, vec![backup_path(&target)]);
}

#[test]
fn apply_upsert_block_twice_is_idempotent_and_creates_backup_once() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    let plan = plan_of(vec![upsert(&target)]);

    apply_ok(&plan);
    let text_after_first = read_text(&target);
    let second_report = apply_ok(&plan);

    assert_eq!(read_text(&target), text_after_first);
    assert_eq!(read_text(&backup_path(&target)), ORIGINAL_USER_TEXT);
    assert!(second_report.applied.is_empty());
    assert!(second_report.backups_created.is_empty());
}

#[test]
fn apply_upsert_block_with_new_body_keeps_original_backup() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    apply_ok(&plan_of(vec![upsert(&target)]));

    let updated = Action::UpsertBlock {
        path: target.clone(),
        body: "new body".to_owned(),
    };
    let report = apply_ok(&plan_of(vec![updated.clone()]));

    assert!(read_text(&target).contains("new body"));
    assert!(!read_text(&target).contains(BLOCK_BODY));
    assert_eq!(read_text(&backup_path(&target)), ORIGINAL_USER_TEXT);
    assert_eq!(report.applied, vec![updated.to_string()]);
    assert!(report.backups_created.is_empty());
}

#[test]
fn apply_upsert_block_never_overwrites_existing_backup() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    fs::write(backup_path(&target), "older backup").expect("seed backup");
    let report = apply_ok(&plan_of(vec![upsert(&target)]));

    assert_eq!(read_text(&backup_path(&target)), "older backup");
    assert!(report.backups_created.is_empty());
    assert!(read_text(&target).contains(RENDERED_BLOCK));
}

#[test]
fn apply_upsert_block_treats_inline_markers_as_plain_text() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    let inline_text = "see <!-- kb:start --> and <!-- kb:end --> inline\n";
    fs::write(&target, inline_text).expect("seed file");
    apply_ok(&plan_of(vec![upsert(&target)]));
    assert_eq!(
        read_text(&target),
        format!("{inline_text}\n{RENDERED_BLOCK}")
    );
}

#[test]
fn apply_remove_block_on_missing_file_is_a_silent_no_op() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    let report = apply_ok(&plan_of(vec![remove_block(&target)]));
    assert_eq!(report, ApplyReport::default());
    assert!(sorted_entry_names(root.path()).is_empty());
}

#[test]
fn apply_remove_block_on_file_without_block_changes_nothing() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    let report = apply_ok(&plan_of(vec![remove_block(&target)]));

    assert_eq!(report, ApplyReport::default());
    assert_eq!(read_text(&target), ORIGINAL_USER_TEXT);
    assert_eq!(sorted_entry_names(root.path()), vec!["CLAUDE.md"]);
}

#[test]
fn apply_remove_block_ignores_inline_markers() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    let inline_text = "text <!-- kb:start --> body <!-- kb:end --> text\n";
    fs::write(&target, inline_text).expect("seed file");
    let report = apply_ok(&plan_of(vec![remove_block(&target)]));
    assert_eq!(report, ApplyReport::default());
    assert_eq!(read_text(&target), inline_text);
}

#[test]
fn apply_upsert_then_remove_block_restores_original_text() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    apply_ok(&plan_of(vec![upsert(&target)]));
    let action = remove_block(&target);
    let report = apply_ok(&plan_of(vec![action.clone()]));

    assert_eq!(read_text(&target), ORIGINAL_USER_TEXT);
    assert_eq!(report.applied, vec![action.to_string()]);
}

#[test]
fn apply_remove_block_creates_backup_before_first_modification() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    let original = format!("{ORIGINAL_USER_TEXT}\n{RENDERED_BLOCK}");
    fs::write(&target, &original).expect("seed file");
    let report = apply_ok(&plan_of(vec![remove_block(&target)]));

    assert_eq!(read_text(&backup_path(&target)), original);
    assert_eq!(report.backups_created, vec![backup_path(&target)]);
}

#[test]
fn apply_remove_block_deletes_file_left_with_only_whitespace() {
    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, format!("\n  \n{RENDERED_BLOCK}\n")).expect("seed file");
    apply_ok(&plan_of(vec![remove_block(&target)]));
    assert!(!target.exists());
}

#[test]
fn apply_remove_block_deletes_file_that_only_held_the_block() {
    let root = workspace();
    let target = root.path().join("agent/CLAUDE.md");
    apply_ok(&plan_of(vec![upsert(&target)]));
    let action = remove_block(&target);
    let report = apply_ok(&plan_of(vec![action.clone()]));

    assert!(!target.exists());
    assert_eq!(report.applied, vec![action.to_string()]);
}

#[test]
fn apply_remove_dir_deletes_folder_recursively() {
    let root = workspace();
    let folder = root.path().join("skills/kb-old");
    fs::create_dir_all(folder.join("references")).expect("seed folder");
    fs::write(folder.join("references/guide.md"), "guide").expect("seed file");
    let action = Action::RemoveDir {
        path: folder.clone(),
    };
    let report = apply_ok(&plan_of(vec![action.clone()]));

    assert!(!folder.exists());
    assert_eq!(report.applied, vec![action.to_string()]);
}

#[test]
fn apply_remove_dir_on_missing_folder_is_a_no_op() {
    let root = workspace();
    let report = apply_ok(&plan_of(vec![Action::RemoveDir {
        path: root.path().join("missing"),
    }]));
    assert_eq!(report, ApplyReport::default());
}

#[test]
fn apply_reports_only_changing_actions_in_plan_order() {
    let root = workspace();
    let unchanged = root.path().join("unchanged.txt");
    fs::write(&unchanged, b"same").expect("seed file");
    let first = write_file(&root.path().join("first.txt"), b"one");
    let last = upsert(&root.path().join("CLAUDE.md"));
    let plan = plan_of(vec![
        first.clone(),
        write_file(&unchanged, b"same"),
        remove_block(&root.path().join("missing.md")),
        last.clone(),
    ]);

    let report = apply_ok(&plan);
    assert_eq!(report.applied, vec![first.to_string(), last.to_string()]);
}

fn assert_corrupt_block_rejected_without_changes(corrupt_text: &str) {
    let root = workspace();
    let first = root.path().join("first.md");
    let corrupt = root.path().join("corrupt.md");
    fs::write(&first, ORIGINAL_USER_TEXT).expect("seed first file");
    fs::write(&corrupt, corrupt_text).expect("seed corrupt file");
    let plan = plan_of(vec![
        write_file(&root.path().join("written.txt"), b"data"),
        upsert(&first),
        upsert(&corrupt),
    ]);

    let error = apply(&plan).expect_err("corrupt block must be rejected");
    match error {
        ExecutorError::CorruptBlock { path, .. } => assert_eq!(path, corrupt),
        other => panic!("expected CorruptBlock, got {other:?}"),
    }
    assert_eq!(read_text(&first), ORIGINAL_USER_TEXT);
    assert_eq!(read_text(&corrupt), corrupt_text);
    assert_eq!(
        sorted_entry_names(root.path()),
        vec!["corrupt.md", "first.md"]
    );
}

#[test]
fn apply_rejects_start_marker_without_end_before_any_change() {
    assert_corrupt_block_rejected_without_changes("text\n<!-- kb:start -->\nbody\n");
}

#[test]
fn apply_rejects_two_blocks_before_any_change() {
    assert_corrupt_block_rejected_without_changes(&format!("{RENDERED_BLOCK}\n{RENDERED_BLOCK}"));
}

#[test]
fn apply_rejects_end_marker_before_start_before_any_change() {
    assert_corrupt_block_rejected_without_changes("<!-- kb:end -->\nbody\n<!-- kb:start -->\n");
}

#[test]
fn apply_rejects_corrupt_block_in_remove_block_target() {
    let root = workspace();
    let corrupt = root.path().join("corrupt.md");
    fs::write(&corrupt, "<!-- kb:start -->\n").expect("seed corrupt file");
    let error = apply(&plan_of(vec![remove_block(&corrupt)])).expect_err("must fail");
    assert!(matches!(error, ExecutorError::CorruptBlock { .. }));
    assert_eq!(sorted_entry_names(root.path()), vec!["corrupt.md"]);
}

#[test]
fn apply_rejects_non_utf8_block_target_before_any_change() {
    let root = workspace();
    let first = root.path().join("first.md");
    let binary = root.path().join("binary.md");
    let invalid_bytes: &[u8] = &[0x66, 0xff, 0xfe, 0x0a];
    fs::write(&first, ORIGINAL_USER_TEXT).expect("seed first file");
    fs::write(&binary, invalid_bytes).expect("seed binary file");
    let plan = plan_of(vec![upsert(&first), remove_block(&binary)]);

    let error = apply(&plan).expect_err("non UTF-8 must be rejected");
    match error {
        ExecutorError::NotUtf8 { path } => assert_eq!(path, binary),
        other => panic!("expected NotUtf8, got {other:?}"),
    }
    assert_eq!(read_text(&first), ORIGINAL_USER_TEXT);
    assert_eq!(fs::read(&binary).expect("binary file"), invalid_bytes);
    assert_eq!(
        sorted_entry_names(root.path()),
        vec!["binary.md", "first.md"]
    );
}

#[cfg(unix)]
#[test]
fn apply_upsert_block_preserves_file_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let root = workspace();
    let target = root.path().join("CLAUDE.md");
    fs::write(&target, ORIGINAL_USER_TEXT).expect("seed file");
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).expect("set mode");
    apply_ok(&plan_of(vec![upsert(&target)]));

    let mode = fs::metadata(&target)
        .expect("metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}
