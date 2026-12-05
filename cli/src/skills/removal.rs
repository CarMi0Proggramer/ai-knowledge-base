use super::destination::{has_marker, inspect_error_at, metadata_if_exists};
use crate::error::SkillsError;
use crate::plan::{Action, Plan};
use std::fs;
use std::path::{Path, PathBuf};

pub fn plan_skills_uninstall(skills_dir: &Path) -> Result<Plan, SkillsError> {
    let mut plan = Plan::new();
    for folder in skill_folders(skills_dir)? {
        if has_marker(&folder)? {
            plan.push(Action::RemoveDir { path: folder });
        } else {
            plan.note(format!(
                "kept {}: it was not created by kb",
                folder.display()
            ));
        }
    }
    Ok(plan)
}

fn skill_folders(skills_dir: &Path) -> Result<Vec<PathBuf>, SkillsError> {
    if !metadata_if_exists(skills_dir)?.is_some_and(|metadata| metadata.is_dir()) {
        return Ok(Vec::new());
    }

    let mut folders = Vec::new();
    for entry in fs::read_dir(skills_dir).map_err(inspect_error_at(skills_dir))? {
        let path = entry.map_err(inspect_error_at(skills_dir))?.path();
        if metadata_if_exists(&path)?.is_some_and(|metadata| metadata.is_dir()) {
            folders.push(path);
        }
    }
    folders.sort();
    Ok(folders)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::MANAGED_MARKER_FILE;
    use tempfile::TempDir;

    fn create_skill(skills_dir: &Path, name: &str, managed: bool) -> PathBuf {
        let folder = skills_dir.join(name);
        fs::create_dir_all(&folder).expect("create skill folder");
        fs::write(folder.join("SKILL.md"), "skill").expect("write SKILL.md");
        if managed {
            fs::write(folder.join(MANAGED_MARKER_FILE), "").expect("write marker");
        }
        folder
    }

    #[test]
    fn missing_skills_dir_gives_empty_plan() {
        let root = TempDir::new().expect("temporary directory");
        let plan = plan_skills_uninstall(&root.path().join("skills")).expect("plan");
        assert_eq!(plan, Plan::new());
    }

    #[test]
    fn managed_folders_are_removed_and_foreign_ones_noted() {
        let root = TempDir::new().expect("temporary directory");
        let managed = create_skill(root.path(), "kb-a", true);
        let foreign = create_skill(root.path(), "mine", false);
        fs::write(root.path().join("loose-file.md"), "text").expect("write loose file");

        let plan = plan_skills_uninstall(root.path()).expect("plan");

        assert_eq!(plan.actions(), [Action::RemoveDir { path: managed }]);
        assert_eq!(
            plan.notes(),
            [format!(
                "kept {}: it was not created by kb",
                foreign.display()
            )]
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_folder_is_not_followed() {
        let root = TempDir::new().expect("temporary directory");
        let outside = TempDir::new().expect("outside directory");
        create_skill(outside.path(), "kb-target", true);
        std::os::unix::fs::symlink(
            outside.path().join("kb-target"),
            root.path().join("kb-link"),
        )
        .expect("create symlink");

        let plan = plan_skills_uninstall(root.path()).expect("plan");

        assert_eq!(plan, Plan::new());
    }
}
