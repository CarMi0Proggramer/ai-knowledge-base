mod destination;
mod diagnosis;
mod removal;

use crate::content::{ContentFile, Skill, SkillOrigin};
use crate::context::instruction_path_text;
use crate::error::SkillsError;
use crate::plan::{Action, Plan, PlannedFile};
use destination::{DestinationState, inspect_destination};
pub use diagnosis::{SkillDiagnoseParams, diagnose_skills};
pub use removal::plan_skills_uninstall;
use std::path::{Path, PathBuf};
use std::string::FromUtf8Error;

pub const MANAGED_MARKER_FILE: &str = ".kb-managed";
pub const INDEX_SKILL_NAME: &str = "kb-good-practices";
pub const REFERENCES_PLACEHOLDER: &str = "{{KB_REFERENCES}}";

const REFERENCES_DIR_NAME: &str = "references";
const SKILL_FILE_NAME: &str = "SKILL.md";

pub struct SkillInstallParams<'a> {
    pub skills_dir: &'a Path,
    pub written_references_dir: &'a Path,
    pub skills: &'a [Skill],
    pub knowledge: &'a [ContentFile],
}

pub fn references_dir(skills_dir: &Path) -> PathBuf {
    skills_dir.join(INDEX_SKILL_NAME).join(REFERENCES_DIR_NAME)
}

pub fn plan_skills_install(params: SkillInstallParams) -> Result<Plan, SkillsError> {
    if !params
        .skills
        .iter()
        .any(|skill| skill.name == INDEX_SKILL_NAME)
    {
        return Err(SkillsError::MissingIndexSkill {
            name: INDEX_SKILL_NAME,
        });
    }

    let mut plan = Plan::new();
    for skill in params.skills {
        let planned_files = installed_files(skill, &params)?;
        let destination = params.skills_dir.join(&skill.name);
        plan.merge(plan_destination(destination, planned_files)?);
    }
    Ok(plan)
}

pub fn render_skill_files(
    skill: &Skill,
    references_dir: &Path,
) -> Result<Vec<PlannedFile>, SkillsError> {
    skill
        .files
        .iter()
        .map(|file| {
            let is_own_skill_file = skill.origin == SkillOrigin::Own
                && file.relative_path == Path::new(SKILL_FILE_NAME);
            let bytes = if is_own_skill_file {
                replace_references_placeholder(file, references_dir).map_err(|_| {
                    SkillsError::SkillFileNotUtf8 {
                        skill: skill.name.clone(),
                        file: file.relative_path.clone(),
                    }
                })?
            } else {
                file.bytes.clone()
            };
            Ok(PlannedFile {
                relative_path: file.relative_path.clone(),
                bytes,
            })
        })
        .collect()
}

fn replace_references_placeholder(
    file: &ContentFile,
    references_dir: &Path,
) -> Result<Vec<u8>, FromUtf8Error> {
    let text = String::from_utf8(file.bytes.clone())?;
    let references = instruction_path_text(references_dir);
    Ok(text
        .replace(REFERENCES_PLACEHOLDER, &references)
        .into_bytes())
}

fn installed_files(
    skill: &Skill,
    params: &SkillInstallParams,
) -> Result<Vec<PlannedFile>, SkillsError> {
    let mut planned_files = render_skill_files(skill, params.written_references_dir)?;
    if skill.name == INDEX_SKILL_NAME {
        planned_files.extend(params.knowledge.iter().map(|file| PlannedFile {
            relative_path: Path::new(REFERENCES_DIR_NAME).join(&file.relative_path),
            bytes: file.bytes.clone(),
        }));
    }
    planned_files.push(PlannedFile {
        relative_path: PathBuf::from(MANAGED_MARKER_FILE),
        bytes: Vec::new(),
    });
    Ok(planned_files)
}

fn plan_destination(
    destination: PathBuf,
    planned_files: Vec<PlannedFile>,
) -> Result<Plan, SkillsError> {
    let mut plan = Plan::new();
    match inspect_destination(&destination, &planned_files)? {
        DestinationState::Missing => plan.push(copy_action(planned_files, destination)),
        DestinationState::Outdated => {
            plan.push(Action::RemoveDir {
                path: destination.clone(),
            });
            plan.push(copy_action(planned_files, destination));
        }
        DestinationState::UpToDate => {}
        DestinationState::Foreign => plan.note(format!(
            "skipped {}: it exists and was not created by kb",
            destination.display()
        )),
    }
    Ok(plan)
}

fn copy_action(from_files: Vec<PlannedFile>, to: PathBuf) -> Action {
    Action::CopyDir { from_files, to }
}

#[cfg(test)]
mod tests;
