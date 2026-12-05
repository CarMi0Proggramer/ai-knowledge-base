use super::discovery::{discover_skills, exclude_projects};
use super::{ContentFile, ContentSource, Skill};
use crate::error::ContentError;
use include_dir::{Dir, DirEntry, include_dir};

static KNOWLEDGE_DIR: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../knowledge");
static SKILLS_DIR: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../skills");

/// Content compiled into the binary.
pub struct EmbeddedContent;

impl ContentSource for EmbeddedContent {
    fn skills(&self) -> Result<Vec<Skill>, ContentError> {
        discover_skills(&collect_files(&SKILLS_DIR))
    }

    fn knowledge_files(&self) -> Vec<ContentFile> {
        exclude_projects(collect_files(&KNOWLEDGE_DIR))
    }
}

fn collect_files(directory: &Dir<'static>) -> Vec<ContentFile> {
    directory
        .entries()
        .iter()
        .flat_map(|entry| match entry {
            DirEntry::Dir(subdirectory) => collect_files(subdirectory),
            DirEntry::File(file) => vec![ContentFile {
                relative_path: file.path().to_path_buf(),
                bytes: file.contents().to_vec(),
            }],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::SkillOrigin;

    #[test]
    fn embedded_skills_include_vendor_security_audit() {
        let skills = EmbeddedContent.skills().expect("embedded skills are valid");
        let security_audit = skills
            .iter()
            .find(|skill| skill.name == "security-audit")
            .expect("security-audit is embedded");
        assert_eq!(security_audit.origin, SkillOrigin::Vendor);
    }

    #[test]
    fn embedded_knowledge_has_no_project_files() {
        let files = EmbeddedContent.knowledge_files();
        assert!(!files.is_empty());
        assert!(
            files
                .iter()
                .all(|file| !file.relative_path.starts_with("projects"))
        );
    }
}
