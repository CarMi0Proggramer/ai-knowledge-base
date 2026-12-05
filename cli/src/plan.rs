use std::fmt;
use std::path::{Path, PathBuf};

pub const NOTE_PREFIX: &str = "note: ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedFile {
    pub relative_path: PathBuf,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    WriteFile {
        path: PathBuf,
        contents: Vec<u8>,
    },
    CopyDir {
        from_files: Vec<PlannedFile>,
        to: PathBuf,
    },
    UpsertBlock {
        path: PathBuf,
        body: String,
    },
    RemoveBlock {
        path: PathBuf,
    },
    RemoveDir {
        path: PathBuf,
    },
    RemoveFile {
        path: PathBuf,
    },
    RemoveDirIfEmpty {
        path: PathBuf,
    },
}

impl Action {
    pub fn verb(&self) -> String {
        match self {
            Action::WriteFile { .. } => "write".to_owned(),
            Action::CopyDir { from_files, .. } => copy_verb(from_files.len()),
            Action::UpsertBlock { .. } => "upsert block in".to_owned(),
            Action::RemoveBlock { .. } => "remove block from".to_owned(),
            Action::RemoveDir { .. } => "remove directory".to_owned(),
            Action::RemoveFile { .. } => "remove file".to_owned(),
            Action::RemoveDirIfEmpty { .. } => "remove directory if empty".to_owned(),
        }
    }

    pub fn target(&self) -> &Path {
        match self {
            Action::WriteFile { path, .. }
            | Action::UpsertBlock { path, .. }
            | Action::RemoveBlock { path }
            | Action::RemoveDir { path }
            | Action::RemoveFile { path }
            | Action::RemoveDirIfEmpty { path } => path,
            Action::CopyDir { to, .. } => to,
        }
    }
}

fn copy_verb(file_count: usize) -> String {
    let noun = if file_count == 1 { "file" } else { "files" };
    format!("copy {file_count} {noun} to")
}

impl fmt::Display for Action {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.verb(), self.target().display())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    actions: Vec<Action>,
    notes: Vec<String>,
}

impl Plan {
    pub fn new() -> Plan {
        Plan::default()
    }

    pub fn push(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn note(&mut self, message: impl Into<String>) {
        self.notes.push(message.into());
    }

    pub fn merge(&mut self, other: Plan) {
        self.actions.extend(other.actions);
        self.notes.extend(other.notes);
    }

    pub fn actions(&self) -> &[Action] {
        &self.actions
    }

    pub fn notes(&self) -> &[String] {
        &self.notes
    }
}

impl fmt::Display for Plan {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for action in &self.actions {
            writeln!(formatter, "{action}")?;
        }
        for note in &self.notes {
            writeln!(formatter, "{NOTE_PREFIX}{note}")?;
        }
        Ok(())
    }
}
