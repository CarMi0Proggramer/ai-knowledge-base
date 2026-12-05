mod support;

use std::fs;
use std::path::{Path, PathBuf};
use support::kb_command_with_home;
use tempfile::TempDir;

const OWN_SKILL_PREFIX: &str = "kb-";
const REFERENCES_FOLDER: &str = "kb-good-practices/references";

fn installed_home() -> TempDir {
    let home = TempDir::new().expect("HOME temporary directory");
    kb_command_with_home(home.path())
        .args(["install", "--agent", "claude"])
        .assert()
        .success();
    home
}

fn skills_dir(home: &Path) -> PathBuf {
    home.join(".claude").join("skills")
}

fn own_skill_texts(home: &Path) -> Vec<(String, String)> {
    let mut texts: Vec<(String, String)> = fs::read_dir(skills_dir(home))
        .expect("installed skills directory")
        .map(|entry| entry.expect("skill entry").path())
        .filter_map(|folder| {
            let name = folder.file_name()?.to_str()?.to_owned();
            name.starts_with(OWN_SKILL_PREFIX).then_some((name, folder))
        })
        .map(|(name, folder)| {
            let text = fs::read_to_string(folder.join("SKILL.md")).expect("readable SKILL.md");
            (name, text)
        })
        .collect();
    texts.sort();
    assert!(!texts.is_empty(), "no kb-* skill was installed");
    texts
}

fn references_paths_in(text: &str) -> Vec<PathBuf> {
    text.split('`')
        .filter(|fragment| fragment.contains(REFERENCES_FOLDER))
        .map(|fragment| {
            let end = fragment
                .find(REFERENCES_FOLDER)
                .expect("fragment contains folder")
                + REFERENCES_FOLDER.len();
            PathBuf::from(&fragment[..end])
        })
        .collect()
}

#[test]
fn installed_own_skills_do_not_mention_kb_home() {
    let home = installed_home();
    for (name, text) in own_skill_texts(home.path()) {
        assert!(!text.contains("KB_HOME"), "{name} still mentions KB_HOME");
    }
}

#[test]
fn installed_own_skills_have_no_unreplaced_placeholder() {
    let home = installed_home();
    for (name, text) in own_skill_texts(home.path()) {
        assert!(!text.contains("{{"), "{name} has an unreplaced placeholder");
    }
}

#[test]
fn installed_skill_references_point_to_existing_folder() {
    let home = installed_home();
    let new_feature = skills_dir(home.path())
        .join("kb-new-feature")
        .join("SKILL.md");
    let text = fs::read_to_string(new_feature).expect("kb-new-feature installed");
    let references = references_paths_in(&text);
    assert!(
        !references.is_empty(),
        "kb-new-feature does not point to references/"
    );
    for path in references {
        assert!(path.is_absolute(), "{} is not absolute", path.display());
        assert!(path.is_dir(), "{} does not exist", path.display());
    }
}

#[test]
fn doctor_is_ok_after_install_with_adapted_skills() {
    let home = installed_home();
    kb_command_with_home(home.path())
        .args(["doctor", "--agent", "claude"])
        .assert()
        .success();
}
