use super::destination::{DestinationState, inspect_destination, inspect_error_at};
use super::{
    MANAGED_MARKER_FILE, REFERENCES_PLACEHOLDER, SKILL_FILE_NAME, SkillInstallParams,
    installed_files,
};
use crate::content::{Skill, SkillOrigin, parse_frontmatter};
use crate::context::AgentKind;
use crate::doctor::{Finding, Findings, OUTDATED_MESSAGE};
use crate::error::SkillsError;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct SkillDiagnoseParams<'a> {
    pub agent: AgentKind,
    pub install: SkillInstallParams<'a>,
}

pub fn diagnose_skills(params: SkillDiagnoseParams) -> Result<Vec<Finding>, SkillsError> {
    let mut findings = Findings::new(params.agent);
    for skill in params.install.skills {
        diagnose_skill(skill, &params.install, &mut findings)?;
    }
    Ok(findings.into_vec())
}

fn diagnose_skill(
    skill: &Skill,
    install: &SkillInstallParams,
    findings: &mut Findings,
) -> Result<(), SkillsError> {
    let folder = install.skills_dir.join(&skill.name);
    let problems_before = findings.problem_count();

    match inspect_destination(&folder, &installed_files(skill, install)?)? {
        DestinationState::Missing => {
            findings.fail(&folder, "skill is missing");
            return Ok(());
        }
        DestinationState::Foreign => {
            findings.fail(
                &folder,
                format!("not managed by kb: {MANAGED_MARKER_FILE} is missing"),
            );
            return Ok(());
        }
        DestinationState::Outdated => findings.warn(&folder, OUTDATED_MESSAGE),
        DestinationState::UpToDate => {}
    }

    check_skill_file(skill, &folder, findings)?;
    for link in broken_symlinks(&folder)? {
        findings.fail(link, "broken symbolic link");
    }
    if findings.problem_count() == problems_before {
        findings.ok(&folder, "skill installed");
    }
    Ok(())
}

fn check_skill_file(
    skill: &Skill,
    folder: &Path,
    findings: &mut Findings,
) -> Result<(), SkillsError> {
    let path = folder.join(SKILL_FILE_NAME);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            findings.fail(path, "SKILL.md is missing");
            return Ok(());
        }
        Err(error) => return Err(inspect_error_at(&path)(error)),
    };
    let Ok(text) = String::from_utf8(bytes) else {
        findings.fail(path, "not valid UTF-8");
        return Ok(());
    };

    match parse_frontmatter(&text) {
        Err(error) => findings.fail(&path, format!("invalid frontmatter: {error}")),
        Ok(frontmatter) if frontmatter.name != skill.name => findings.fail(
            &path,
            format!(
                "frontmatter name `{}` does not match the folder `{}`",
                frontmatter.name, skill.name
            ),
        ),
        Ok(_) => {}
    }
    if skill.origin == SkillOrigin::Own && text.contains(REFERENCES_PLACEHOLDER) {
        findings.fail(&path, format!("unreplaced {REFERENCES_PLACEHOLDER}"));
    }
    Ok(())
}

fn broken_symlinks(directory: &Path) -> Result<Vec<PathBuf>, SkillsError> {
    let mut broken = Vec::new();
    collect_broken_symlinks(directory, &mut broken)?;
    broken.sort();
    Ok(broken)
}

fn collect_broken_symlinks(directory: &Path, broken: &mut Vec<PathBuf>) -> Result<(), SkillsError> {
    for entry in fs::read_dir(directory).map_err(inspect_error_at(directory))? {
        let path = entry.map_err(inspect_error_at(directory))?.path();
        let file_type = fs::symlink_metadata(&path)
            .map_err(inspect_error_at(&path))?
            .file_type();

        if file_type.is_symlink() && fs::metadata(&path).is_err() {
            broken.push(path);
        } else if file_type.is_dir() {
            collect_broken_symlinks(&path, broken)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn folder_without_symlinks_has_no_broken_links() {
        let root = TempDir::new().expect("temporary directory");
        fs::create_dir_all(root.path().join("nested")).expect("create nested");
        fs::write(root.path().join("nested/file.md"), "text").expect("write file");
        assert!(broken_symlinks(root.path()).expect("walk").is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn only_dangling_symlinks_are_reported() {
        let root = TempDir::new().expect("temporary directory");
        fs::write(root.path().join("target.md"), "text").expect("write target");
        let valid = root.path().join("valid.md");
        let dangling = root.path().join("nested/dangling.md");
        fs::create_dir_all(root.path().join("nested")).expect("create nested");
        std::os::unix::fs::symlink(root.path().join("target.md"), &valid).expect("valid link");
        std::os::unix::fs::symlink(root.path().join("gone.md"), &dangling).expect("dangling link");

        assert_eq!(broken_symlinks(root.path()).expect("walk"), vec![dangling]);
    }
}
