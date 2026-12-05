use super::frontmatter::parse_frontmatter;
use super::{ContentFile, Skill, SkillOrigin};
use crate::error::ContentError;
use std::collections::{BTreeMap, HashSet};
use std::path::{Component, Path, PathBuf};

const SKILL_FILE_NAME: &str = "SKILL.md";
const VENDOR_DIR_NAME: &str = "vendor";
const PROJECTS_DIR_NAME: &str = "projects";

type SkillFolderKey = (SkillOrigin, String);

/// Finds the skills in a tree whose paths are relative to the `skills/` root.
/// Skills in `<x>/` and `vendor/<x>/` are flattened into one list. Files that
/// are not inside a skill folder (README.md, vendor/manifest.json) are ignored.
pub fn discover_skills(files: &[ContentFile]) -> Result<Vec<Skill>, ContentError> {
    let mut folders: BTreeMap<SkillFolderKey, Vec<ContentFile>> = BTreeMap::new();
    for file in files {
        if let Some((key, inner_path)) = locate_in_skill_folder(&file.relative_path) {
            folders.entry(key).or_default().push(ContentFile {
                relative_path: inner_path,
                bytes: file.bytes.clone(),
            });
        }
    }

    let mut seen_names = HashSet::new();
    let mut skills = Vec::new();
    for ((origin, folder), folder_files) in folders {
        let Some(skill) = build_skill(&origin, &folder, folder_files)? else {
            continue;
        };

        if !seen_names.insert(skill.name.clone()) {
            return Err(ContentError::DuplicateSkillName { name: skill.name });
        }

        skills.push(skill);
    }

    Ok(skills)
}

/// Keeps every knowledge file except the private ones under `projects/`.
///
/// `projects/` holds private per-repo rules, so it is not installed in v1.
/// This may change in a later version.
pub fn exclude_projects(files: Vec<ContentFile>) -> Vec<ContentFile> {
    files
        .into_iter()
        .filter(|file| first_component(&file.relative_path) != Some(PROJECTS_DIR_NAME))
        .collect()
}

fn build_skill(
    origin: &SkillOrigin,
    folder: &str,
    files: Vec<ContentFile>,
) -> Result<Option<Skill>, ContentError> {
    let Some(skill_file) = files
        .iter()
        .find(|file| file.relative_path == Path::new(SKILL_FILE_NAME))
    else {
        return Ok(None);
    };

    let text =
        std::str::from_utf8(&skill_file.bytes).map_err(|_| ContentError::SkillFileNotUtf8 {
            skill: folder.to_string(),
        })?;

    let frontmatter =
        parse_frontmatter(text).map_err(|source| ContentError::InvalidFrontmatter {
            skill: folder.to_string(),
            source,
        })?;

    if frontmatter.name != folder {
        return Err(ContentError::NameMismatch {
            folder: folder.to_string(),
            declared: frontmatter.name,
        });
    }

    Ok(Some(Skill {
        name: frontmatter.name,
        description: frontmatter.description,
        origin: *origin,
        files,
    }))
}

/// Returns the skill folder a file belongs to and its path inside that folder.
fn locate_in_skill_folder(path: &Path) -> Option<(SkillFolderKey, PathBuf)> {
    let parts: Vec<&str> = path
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect();

    match parts.as_slice() {
        [VENDOR_DIR_NAME, folder, inner @ ..] if !inner.is_empty() => Some((
            (SkillOrigin::Vendor, folder.to_string()),
            inner.iter().collect(),
        )),
        [folder, inner @ ..] if *folder != VENDOR_DIR_NAME && !inner.is_empty() => Some((
            (SkillOrigin::Own, folder.to_string()),
            inner.iter().collect(),
        )),
        _ => None,
    }
}

fn first_component(path: &Path) -> Option<&str> {
    match path.components().next()? {
        Component::Normal(part) => part.to_str(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> ContentFile {
        ContentFile {
            relative_path: PathBuf::from(path),
            bytes: text.as_bytes().to_vec(),
        }
    }

    fn skill_file(path: &str, name: &str) -> ContentFile {
        file(
            path,
            &format!("---\nname: {name}\ndescription: Text\n---\n"),
        )
    }

    #[test]
    fn discovery_flattens_vendor_skills() {
        let files = [
            skill_file("kb-a/SKILL.md", "kb-a"),
            file("kb-a/notes/extra.md", "extra"),
            skill_file("vendor/ext/SKILL.md", "ext"),
        ];
        let skills = discover_skills(&files).expect("valid tree");
        let found: Vec<(&str, SkillOrigin)> = skills
            .iter()
            .map(|skill| (skill.name.as_str(), skill.origin))
            .collect();
        assert_eq!(
            found,
            [("kb-a", SkillOrigin::Own), ("ext", SkillOrigin::Vendor)]
        );
        assert_eq!(skills[0].files.len(), 2);
        assert_eq!(
            skills[0].files[1].relative_path,
            PathBuf::from("notes/extra.md")
        );
    }

    #[test]
    fn discovery_ignores_readme_and_manifest() {
        let files = [
            file("README.md", "# Skills"),
            file("vendor/manifest.json", "{}"),
            skill_file("kb-a/SKILL.md", "kb-a"),
        ];
        let skills = discover_skills(&files).expect("valid tree");
        assert_eq!(skills.len(), 1);
    }

    #[test]
    fn discovery_rejects_duplicate_names() {
        let files = [
            skill_file("same/SKILL.md", "same"),
            skill_file("vendor/same/SKILL.md", "same"),
        ];
        assert_eq!(
            discover_skills(&files),
            Err(ContentError::DuplicateSkillName {
                name: "same".to_string()
            })
        );
    }

    #[test]
    fn discovery_rejects_name_folder_mismatch() {
        let files = [skill_file("kb-a/SKILL.md", "other")];
        assert_eq!(
            discover_skills(&files),
            Err(ContentError::NameMismatch {
                folder: "kb-a".to_string(),
                declared: "other".to_string()
            })
        );
    }

    #[test]
    fn discovery_reports_invalid_frontmatter_with_skill_name() {
        let files = [file("kb-a/SKILL.md", "no frontmatter")];
        let error = discover_skills(&files).expect_err("invalid frontmatter");
        assert!(matches!(
            error,
            ContentError::InvalidFrontmatter { ref skill, .. } if skill == "kb-a"
        ));
    }

    #[test]
    fn knowledge_files_exclude_projects() {
        let files = vec![
            file("standards/testing.md", "a"),
            file("projects/x.md", "b"),
            file("projects/nested/y.md", "c"),
        ];
        let kept = exclude_projects(files);
        assert_eq!(kept, [file("standards/testing.md", "a")]);
    }
}
