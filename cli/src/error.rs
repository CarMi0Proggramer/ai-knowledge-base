use thiserror::Error;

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
