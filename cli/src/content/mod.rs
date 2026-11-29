mod discovery;
mod embedded;
mod frontmatter;

pub use embedded::EmbeddedContent;

use crate::error::ContentError;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentFile {
    pub relative_path: PathBuf,
    // Read by the installers (tasks 05 to 08).
    #[allow(dead_code)]
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SkillOrigin {
    Own,
    Vendor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    // Read by the skill installer (task 07).
    #[allow(dead_code)]
    pub description: String,
    pub origin: SkillOrigin,
    /// Paths are relative to the skill folder.
    #[allow(dead_code)]
    pub files: Vec<ContentFile>,
}

pub trait ContentSource {
    fn skills(&self) -> Result<Vec<Skill>, ContentError>;
    fn knowledge_files(&self) -> Vec<ContentFile>;
}
