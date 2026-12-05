use crate::block::BlockError;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExecutorError {
    #[error("`{path}` has a corrupt kb block")]
    CorruptBlock {
        path: PathBuf,
        #[source]
        source: BlockError,
    },

    #[error("`{path}` is not valid UTF-8")]
    NotUtf8 { path: PathBuf },

    #[error("`{path}` does not end in a file name")]
    PathHasNoFileName { path: PathBuf },

    #[error("planned file path `{path}` must be relative and stay inside its destination")]
    UnsafeRelativePath { path: PathBuf },

    #[error("I/O error on `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Error)]
pub enum ContextError {
    #[error("environment variable {variable} is not set")]
    HomeNotSet { variable: &'static str },

    #[error("environment variable {variable} is empty")]
    HomeEmpty { variable: &'static str },

    #[error("could not determine the current directory")]
    CurrentDirUnavailable {
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum FrontmatterError {
    #[error("the file has no frontmatter block between `---` lines")]
    MissingBlock,

    #[error("the frontmatter has no `{field}` field")]
    MissingField { field: &'static str },
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum ContentError {
    #[error("skill `{skill}`: SKILL.md is not valid UTF-8")]
    SkillFileNotUtf8 { skill: String },

    #[error("skill `{skill}`: invalid SKILL.md frontmatter")]
    InvalidFrontmatter {
        skill: String,
        #[source]
        source: FrontmatterError,
    },

    #[error("skill folder `{folder}` declares the name `{declared}` in its frontmatter")]
    NameMismatch { folder: String, declared: String },

    #[error("duplicate skill name `{name}`")]
    DuplicateSkillName { name: String },
}

#[derive(Debug, Error)]
pub enum SkillsError {
    #[error("skill `{skill}`: `{file}` is not valid UTF-8")]
    SkillFileNotUtf8 { skill: String, file: PathBuf },

    #[error("the index skill `{name}` is missing from the content")]
    MissingIndexSkill { name: &'static str },

    #[error("could not inspect `{path}`")]
    Inspect {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Error)]
pub enum AgentError {
    #[error("{agent}: {operation} is not implemented yet")]
    NotImplemented {
        agent: &'static str,
        operation: &'static str,
    },

    #[error("could not inspect `{path}`")]
    Inspect {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Content(#[from] ContentError),

    #[error(transparent)]
    Skills(#[from] SkillsError),
}
