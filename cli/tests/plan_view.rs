use kb::executor::ApplyReport;
use kb::plan::{Action, Plan, PlannedFile};
use kb::ui::plan_view::{plan_lines, report_lines};
use kb::ui::theme::ColorDepth;
use kb::ui::{OutputMode, Ui};
use std::path::PathBuf;

const ESCAPE_CHARACTER: char = '\u{1b}';
const HIGHLIGHT_TRUE_COLOR: &str = "38;2;196;181;253m";

fn plain_ui() -> Ui {
    Ui::new(OutputMode::Plain, ColorDepth::TrueColor)
}

fn styled_ui() -> Ui {
    Ui::new(OutputMode::Styled, ColorDepth::TrueColor)
}

fn sample_plan() -> Plan {
    let mut plan = Plan::new();
    plan.push(Action::WriteFile {
        path: PathBuf::from("/home/user/.kb/manifest.json"),
        contents: b"{}".to_vec(),
    });
    plan.push(Action::CopyDir {
        from_files: vec![PlannedFile {
            relative_path: PathBuf::from("SKILL.md"),
            bytes: b"skill".to_vec(),
        }],
        to: PathBuf::from("/home/user/.claude/skills/kb-example"),
    });
    plan.push(Action::UpsertBlock {
        path: PathBuf::from("/home/user/.claude/CLAUDE.md"),
        body: "body".to_owned(),
    });
    plan.push(Action::RemoveBlock {
        path: PathBuf::from("/home/user/.kiro/steering/kb.md"),
    });
    plan.push(Action::RemoveDir {
        path: PathBuf::from("/home/user/.kiro/skills/kb-old"),
    });
    plan.note("skill kb-vendor is vendored");
    plan
}

fn sample_report() -> ApplyReport {
    ApplyReport {
        applied: vec![
            "write /home/user/.kb/manifest.json".to_owned(),
            "upsert block in /home/user/.claude/CLAUDE.md".to_owned(),
        ],
        backups_created: vec![PathBuf::from("/home/user/.claude/CLAUDE.md.kb-bak")],
    }
}

#[test]
fn plain_plan_lines_match_plan_display_exactly() {
    let plan = sample_plan();
    let rendered = plan_lines(&plain_ui(), &plan).join("\n") + "\n";
    assert_eq!(rendered, plan.to_string());
}

#[test]
fn plain_plan_lines_have_no_escape_codes() {
    let lines = plan_lines(&plain_ui(), &sample_plan());
    assert!(lines.iter().all(|line| !line.contains(ESCAPE_CHARACTER)));
}

#[test]
fn styled_plan_lines_contain_escape_codes() {
    let lines = plan_lines(&styled_ui(), &sample_plan());
    assert!(lines.iter().any(|line| line.contains(ESCAPE_CHARACTER)));
}

#[test]
fn styled_plan_lines_keep_every_target_path_verbatim() {
    let plan = sample_plan();
    let lines = plan_lines(&styled_ui(), &plan);
    for action in plan.actions() {
        let target = action.target().display().to_string();
        assert!(
            lines.iter().any(|line| line.contains(&target)),
            "target {target} missing from styled lines {lines:?}"
        );
    }
}

#[test]
fn styled_plan_lines_keep_every_note_verbatim() {
    let plan = sample_plan();
    let lines = plan_lines(&styled_ui(), &plan);
    for note in plan.notes() {
        assert!(
            lines.iter().any(|line| line.contains(note.as_str())),
            "note {note} missing from styled lines {lines:?}"
        );
    }
}

#[test]
fn styled_plan_lines_paint_targets_with_highlight_color() {
    let plan = sample_plan();
    let lines = plan_lines(&styled_ui(), &plan);
    for (line, action) in lines.iter().zip(plan.actions()) {
        let highlighted_target = format!("{HIGHLIGHT_TRUE_COLOR}{}", action.target().display());
        assert!(
            line.contains(&highlighted_target),
            "target not highlighted in {line:?}"
        );
    }
}

#[test]
fn plain_report_lines_list_applied_entries_then_backups() {
    let lines = report_lines(&plain_ui(), &sample_report());
    assert_eq!(
        lines,
        vec![
            "write /home/user/.kb/manifest.json".to_owned(),
            "upsert block in /home/user/.claude/CLAUDE.md".to_owned(),
            "backup: /home/user/.claude/CLAUDE.md.kb-bak".to_owned(),
        ]
    );
}

#[test]
fn plain_report_lines_for_empty_report_say_nothing_to_change() {
    let lines = report_lines(&plain_ui(), &ApplyReport::default());
    assert_eq!(lines, vec!["nothing to change".to_owned()]);
}

#[test]
fn plain_report_lines_with_only_backups_list_backups() {
    let report = ApplyReport {
        applied: Vec::new(),
        backups_created: vec![PathBuf::from("/project/CLAUDE.md.kb-bak")],
    };
    let lines = report_lines(&plain_ui(), &report);
    assert_eq!(lines, vec!["backup: /project/CLAUDE.md.kb-bak".to_owned()]);
}

#[test]
fn plain_report_lines_have_no_escape_codes() {
    let lines = report_lines(&plain_ui(), &sample_report());
    assert!(lines.iter().all(|line| !line.contains(ESCAPE_CHARACTER)));
}
