use super::*;
use std::fs;
use tempfile::TempDir;

const OWN_SKILL_TEXT: &str = "---\nname: kb-a\n---\nRead {{KB_REFERENCES}}/standards/testing.md\n";
const REFERENCES: &str = "/home/demo/.claude/skills/kb-good-practices/references";

fn content_file(relative_path: &str, bytes: &[u8]) -> ContentFile {
    ContentFile {
        relative_path: PathBuf::from(relative_path),
        bytes: bytes.to_vec(),
    }
}

fn skill(name: &str, origin: SkillOrigin, files: Vec<ContentFile>) -> Skill {
    Skill {
        name: name.to_owned(),
        description: "Text".to_owned(),
        origin,
        files,
    }
}

fn own_skill(name: &str) -> Skill {
    skill(
        name,
        SkillOrigin::Own,
        vec![
            content_file("SKILL.md", OWN_SKILL_TEXT.as_bytes()),
            content_file("notes.md", b"{{KB_REFERENCES}} stays in other files"),
        ],
    )
}

fn sample_skills() -> Vec<Skill> {
    vec![own_skill(INDEX_SKILL_NAME), own_skill("kb-a")]
}

fn sample_knowledge() -> Vec<ContentFile> {
    vec![content_file("standards/testing.md", b"# Testing")]
}

fn plan_for(skills_dir: &Path, skills: &[Skill]) -> Result<Plan, SkillsError> {
    plan_skills_install(SkillInstallParams {
        skills_dir,
        written_references_dir: Path::new(REFERENCES),
        skills,
        knowledge: &sample_knowledge(),
    })
}

fn copied_paths(action: &Action) -> Vec<PathBuf> {
    match action {
        Action::CopyDir { from_files, .. } => from_files
            .iter()
            .map(|planned_file| planned_file.relative_path.clone())
            .collect(),
        other => panic!("expected CopyDir, got {other:?}"),
    }
}

#[test]
fn render_skill_files_replaces_marker_only_in_own_skills() {
    let vendor_text = OWN_SKILL_TEXT.as_bytes();
    let vendor_skill = skill(
        "ext",
        SkillOrigin::Vendor,
        vec![content_file("SKILL.md", vendor_text)],
    );
    let references = Path::new(REFERENCES);

    let own_files = render_skill_files(&own_skill("kb-a"), references).expect("own skill");
    let vendor_files = render_skill_files(&vendor_skill, references).expect("vendor skill");

    let own_text = String::from_utf8(own_files[0].bytes.clone()).expect("UTF-8");
    assert_eq!(
        own_text,
        format!("---\nname: kb-a\n---\nRead {REFERENCES}/standards/testing.md\n")
    );
    assert_eq!(
        own_files[1].bytes,
        b"{{KB_REFERENCES}} stays in other files"
    );
    assert_eq!(vendor_files[0].bytes, vendor_text);
}

#[test]
fn render_skill_files_reports_skill_with_invalid_utf8() {
    let broken = skill(
        "kb-a",
        SkillOrigin::Own,
        vec![content_file("SKILL.md", &[0xff, 0xfe])],
    );

    let error = render_skill_files(&broken, Path::new(REFERENCES)).expect_err("not UTF-8");

    assert!(matches!(error, SkillsError::SkillFileNotUtf8 { ref skill, .. } if skill == "kb-a"));
}

#[test]
fn plan_copies_each_missing_skill_with_marker() {
    let skills_dir = TempDir::new().expect("temporary directory");

    let plan = plan_for(skills_dir.path(), &sample_skills()).expect("plan");

    assert_eq!(plan.actions().len(), 2);
    let index_paths = copied_paths(&plan.actions()[0]);
    assert!(index_paths.contains(&PathBuf::from(MANAGED_MARKER_FILE)));
    assert!(index_paths.contains(&PathBuf::from("references/standards/testing.md")));
    let other_paths = copied_paths(&plan.actions()[1]);
    assert!(other_paths.contains(&PathBuf::from(MANAGED_MARKER_FILE)));
    assert!(
        !other_paths
            .iter()
            .any(|path| path.starts_with("references"))
    );
}

#[test]
fn plan_skips_foreign_folder_with_note() {
    let skills_dir = TempDir::new().expect("temporary directory");
    fs::create_dir(skills_dir.path().join("kb-a")).expect("foreign folder");

    let plan = plan_for(skills_dir.path(), &sample_skills()).expect("plan");

    assert_eq!(plan.actions().len(), 1);
    assert_eq!(
        plan.actions()[0].target(),
        skills_dir.path().join(INDEX_SKILL_NAME)
    );
    assert_eq!(plan.notes().len(), 1);
    assert!(plan.notes()[0].contains("not created by kb"));
}

#[test]
fn plan_replaces_outdated_managed_folder() {
    let skills_dir = TempDir::new().expect("temporary directory");
    let managed = skills_dir.path().join("kb-a");
    fs::create_dir(&managed).expect("managed folder");
    fs::write(managed.join(MANAGED_MARKER_FILE), "").expect("marker");

    let plan = plan_for(skills_dir.path(), &sample_skills()).expect("plan");

    assert_eq!(plan.actions()[1], Action::RemoveDir { path: managed });
    assert!(matches!(plan.actions()[2], Action::CopyDir { .. }));
}

#[test]
fn plan_fails_without_index_skill() {
    let skills_dir = TempDir::new().expect("temporary directory");

    let result = plan_for(skills_dir.path(), &[own_skill("kb-a")]);

    assert!(matches!(
        result,
        Err(SkillsError::MissingIndexSkill { name }) if name == INDEX_SKILL_NAME
    ));
}
