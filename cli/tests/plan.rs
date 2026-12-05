use kb::plan::{Action, Plan, PlannedFile};
use std::path::{Path, PathBuf};

fn planned_file(relative_path: &str) -> PlannedFile {
    PlannedFile {
        relative_path: PathBuf::from(relative_path),
        bytes: b"content".to_vec(),
    }
}

fn copy_dir_action(file_count: usize) -> Action {
    Action::CopyDir {
        from_files: (0..file_count)
            .map(|index| planned_file(&format!("file-{index}.md")))
            .collect(),
        to: PathBuf::from("/home/user/.claude/skills/kb-example"),
    }
}

#[test]
fn write_file_action_displays_write_and_path() {
    let action = Action::WriteFile {
        path: PathBuf::from("/home/user/.kb/manifest.json"),
        contents: b"{}".to_vec(),
    };
    assert_eq!(action.verb(), "write");
    assert_eq!(action.target(), Path::new("/home/user/.kb/manifest.json"));
    assert_eq!(action.to_string(), "write /home/user/.kb/manifest.json");
}

#[test]
fn copy_dir_action_with_one_file_uses_singular_noun() {
    let action = copy_dir_action(1);
    assert_eq!(action.verb(), "copy 1 file to");
    assert_eq!(
        action.target(),
        Path::new("/home/user/.claude/skills/kb-example")
    );
    assert_eq!(
        action.to_string(),
        "copy 1 file to /home/user/.claude/skills/kb-example"
    );
}

#[test]
fn copy_dir_action_with_several_files_uses_plural_noun() {
    assert_eq!(
        copy_dir_action(3).to_string(),
        "copy 3 files to /home/user/.claude/skills/kb-example"
    );
}

#[test]
fn copy_dir_action_with_no_files_uses_plural_noun() {
    assert_eq!(
        copy_dir_action(0).to_string(),
        "copy 0 files to /home/user/.claude/skills/kb-example"
    );
}

#[test]
fn upsert_block_action_displays_upsert_block_in_path() {
    let action = Action::UpsertBlock {
        path: PathBuf::from("/home/user/.claude/CLAUDE.md"),
        body: "body".to_owned(),
    };
    assert_eq!(action.verb(), "upsert block in");
    assert_eq!(action.target(), Path::new("/home/user/.claude/CLAUDE.md"));
    assert_eq!(
        action.to_string(),
        "upsert block in /home/user/.claude/CLAUDE.md"
    );
}

#[test]
fn remove_block_action_displays_remove_block_from_path() {
    let action = Action::RemoveBlock {
        path: PathBuf::from("/home/user/.claude/CLAUDE.md"),
    };
    assert_eq!(action.verb(), "remove block from");
    assert_eq!(action.target(), Path::new("/home/user/.claude/CLAUDE.md"));
    assert_eq!(
        action.to_string(),
        "remove block from /home/user/.claude/CLAUDE.md"
    );
}

#[test]
fn remove_dir_action_displays_remove_directory_path() {
    let action = Action::RemoveDir {
        path: PathBuf::from("/home/user/.kiro/skills/kb-old"),
    };
    assert_eq!(action.verb(), "remove directory");
    assert_eq!(action.target(), Path::new("/home/user/.kiro/skills/kb-old"));
    assert_eq!(
        action.to_string(),
        "remove directory /home/user/.kiro/skills/kb-old"
    );
}

#[test]
fn remove_file_action_displays_remove_file_path() {
    let action = Action::RemoveFile {
        path: PathBuf::from("/home/user/.kiro/steering/kb.md"),
    };
    assert_eq!(action.verb(), "remove file");
    assert_eq!(
        action.target(),
        Path::new("/home/user/.kiro/steering/kb.md")
    );
    assert_eq!(
        action.to_string(),
        "remove file /home/user/.kiro/steering/kb.md"
    );
}

#[test]
fn remove_dir_if_empty_action_displays_its_condition() {
    let action = Action::RemoveDirIfEmpty {
        path: PathBuf::from("/home/user/.kiro"),
    };
    assert_eq!(action.verb(), "remove directory if empty");
    assert_eq!(
        action.to_string(),
        "remove directory if empty /home/user/.kiro"
    );
}

#[test]
fn new_plan_is_empty_and_displays_as_empty_string() {
    let plan = Plan::new();
    assert!(plan.actions().is_empty());
    assert!(plan.notes().is_empty());
    assert_eq!(plan.to_string(), "");
}

#[test]
fn plan_keeps_actions_and_notes_in_insertion_order() {
    let first = Action::RemoveDir {
        path: PathBuf::from("/first"),
    };
    let second = Action::RemoveBlock {
        path: PathBuf::from("/second"),
    };
    let mut plan = Plan::new();
    plan.push(first.clone());
    plan.note("first note");
    plan.push(second.clone());
    plan.note(String::from("second note"));

    assert_eq!(plan.actions(), &[first, second]);
    assert_eq!(
        plan.notes(),
        &["first note".to_owned(), "second note".to_owned()]
    );
}

#[test]
fn plan_displays_one_line_per_action_then_one_line_per_note() {
    let mut plan = Plan::new();
    plan.note("skill kb-example is vendored");
    plan.push(Action::RemoveDir {
        path: PathBuf::from("/old"),
    });
    plan.push(Action::RemoveBlock {
        path: PathBuf::from("/agent/CLAUDE.md"),
    });

    assert_eq!(
        plan.to_string(),
        "remove directory /old\nremove block from /agent/CLAUDE.md\nnote: skill kb-example is vendored\n"
    );
}

#[test]
fn plan_with_only_notes_displays_only_note_lines() {
    let mut plan = Plan::new();
    plan.note("nothing installed");
    assert_eq!(plan.to_string(), "note: nothing installed\n");
}

#[test]
fn merge_appends_other_actions_and_notes_after_existing_ones() {
    let mut plan = Plan::new();
    plan.push(Action::RemoveDir {
        path: PathBuf::from("/a-dir"),
    });
    plan.note("own note");

    let mut other = Plan::new();
    other.push(Action::RemoveBlock {
        path: PathBuf::from("/other.md"),
    });
    other.push(Action::RemoveDir {
        path: PathBuf::from("/other-dir"),
    });
    other.note("other note");

    plan.merge(other);

    let targets: Vec<&Path> = plan
        .actions()
        .iter()
        .map(|action| action.target())
        .collect();
    assert_eq!(
        targets,
        vec![
            Path::new("/a-dir"),
            Path::new("/other.md"),
            Path::new("/other-dir")
        ]
    );
    assert_eq!(
        plan.notes(),
        &["own note".to_owned(), "other note".to_owned()]
    );
}

#[test]
fn merging_an_empty_plan_changes_nothing() {
    let mut plan = Plan::new();
    plan.push(Action::RemoveDir {
        path: PathBuf::from("/kept"),
    });
    let before = plan.clone();
    plan.merge(Plan::new());
    assert_eq!(plan, before);
}

#[test]
fn building_and_displaying_a_plan_does_not_touch_disk() {
    let workspace = tempfile::TempDir::new().expect("temporary workspace");
    let mut plan = Plan::new();
    plan.push(Action::WriteFile {
        path: workspace.path().join("nested/file.txt"),
        contents: b"text".to_vec(),
    });
    plan.push(Action::UpsertBlock {
        path: workspace.path().join("CLAUDE.md"),
        body: "body".to_owned(),
    });
    plan.push(Action::RemoveDir {
        path: workspace.path().to_path_buf(),
    });
    let _ = plan.to_string();

    assert!(workspace.path().exists());
    let entries = std::fs::read_dir(workspace.path())
        .expect("read workspace")
        .count();
    assert_eq!(entries, 0);
}
