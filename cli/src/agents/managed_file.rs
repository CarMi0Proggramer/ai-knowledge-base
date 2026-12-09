use super::shared::read_if_exists;
use super::stub::unreplaced_placeholder;
use crate::doctor::{Findings, OUTDATED_MESSAGE};
use crate::error::AgentError;
use crate::plan::{Action, Plan};
use std::fs;
use std::io;
use std::path::Path;

pub const MANAGED_MARKER_LINE: &str = "<!-- kb:managed -->";

#[derive(Clone, Copy, Debug)]
pub struct ManagedFileSpec {
    pub frontmatter: &'static str,
    pub missing_frontmatter_message: &'static str,
    pub ok_message: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedFileState {
    Missing,
    Managed,
    Foreign,
}

pub struct ManagedFileInstall<'a> {
    pub path: &'a Path,
    pub spec: &'a ManagedFileSpec,
    pub stub: &'a str,
}

pub struct ManagedFileDiagnosis<'a> {
    pub path: &'a Path,
    pub spec: &'a ManagedFileSpec,
    pub expected_stub: &'a str,
}

pub fn render_contents(spec: &ManagedFileSpec, stub: &str) -> String {
    format!("{}{MANAGED_MARKER_LINE}\n\n{stub}\n", spec.frontmatter)
}

pub fn inspect_file(path: &Path) -> Result<ManagedFileState, AgentError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(read_error) if read_error.kind() == io::ErrorKind::NotFound => {
            return Ok(ManagedFileState::Missing);
        }
        Err(source) => {
            return Err(AgentError::Inspect {
                path: path.to_owned(),
                source,
            });
        }
    };

    if !metadata.is_file() {
        return Ok(ManagedFileState::Foreign);
    }

    let bytes = fs::read(path).map_err(|source| AgentError::Inspect {
        path: path.to_owned(),
        source,
    })?;

    let has_marker = String::from_utf8_lossy(&bytes)
        .lines()
        .any(|line| line == MANAGED_MARKER_LINE);
    Ok(if has_marker {
        ManagedFileState::Managed
    } else {
        ManagedFileState::Foreign
    })
}

pub fn plan_install(params: ManagedFileInstall, plan: &mut Plan) -> Result<(), AgentError> {
    match inspect_file(params.path)? {
        ManagedFileState::Missing | ManagedFileState::Managed => plan.push(Action::WriteFile {
            contents: render_contents(params.spec, params.stub).into_bytes(),
            path: params.path.to_owned(),
        }),
        ManagedFileState::Foreign => plan.note(format!(
            "skipped {}: it exists and was not created by kb",
            params.path.display()
        )),
    }
    Ok(())
}

pub fn plan_uninstall(path: &Path, plan: &mut Plan) -> Result<(), AgentError> {
    match inspect_file(path)? {
        ManagedFileState::Managed => plan.push(Action::RemoveFile {
            path: path.to_owned(),
        }),
        ManagedFileState::Foreign => {
            plan.note(format!("kept {}: it was not created by kb", path.display()))
        }
        ManagedFileState::Missing => {}
    }
    Ok(())
}

pub fn diagnose(params: ManagedFileDiagnosis, findings: &mut Findings) -> Result<bool, AgentError> {
    let metadata = match fs::symlink_metadata(params.path) {
        Ok(metadata) => metadata,
        Err(read_error) if read_error.kind() == io::ErrorKind::NotFound => {
            findings.fail(params.path, "file is missing");
            return Ok(false);
        }
        Err(source) => {
            return Err(AgentError::Inspect {
                path: params.path.to_owned(),
                source,
            });
        }
    };
    if metadata.file_type().is_symlink() {
        findings.fail(params.path, "symbolic link is not managed by kb");
        return Ok(true);
    }
    if !metadata.is_file() {
        findings.fail(params.path, "expected a regular file");
        return Ok(true);
    }

    let Some(bytes) = read_if_exists(params.path)? else {
        findings.fail(params.path, "file is missing");
        return Ok(false);
    };
    let text = String::from_utf8_lossy(&bytes);
    let problems_before = findings.problem_count();

    if !text.starts_with(params.spec.frontmatter) {
        findings.fail(params.path, params.spec.missing_frontmatter_message);
    }
    if !text.lines().any(|line| line == MANAGED_MARKER_LINE) {
        findings.fail(
            params.path,
            format!("missing the {MANAGED_MARKER_LINE} line"),
        );
    }
    if let Some(placeholder) = unreplaced_placeholder(&text) {
        findings.fail(params.path, format!("unreplaced {placeholder}"));
    }
    if findings.problem_count() == problems_before {
        let expected = render_contents(params.spec, params.expected_stub);
        if text == expected {
            findings.ok(params.path, params.spec.ok_message);
        } else {
            findings.warn(params.path, OUTDATED_MESSAGE);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const TEST_SPEC: ManagedFileSpec = ManagedFileSpec {
        frontmatter: "---\nmode: always\n---\n",
        missing_frontmatter_message: "missing mode frontmatter",
        ok_message: "file present",
    };

    #[test]
    fn render_contents_starts_with_frontmatter_then_marker() {
        let contents = render_contents(&TEST_SPEC, "# Stub");
        assert_eq!(
            contents,
            "---\nmode: always\n---\n<!-- kb:managed -->\n\n# Stub\n"
        );
    }

    #[test]
    fn missing_file_is_missing() {
        let directory = TempDir::new().expect("temporary directory");
        let state = inspect_file(&directory.path().join("kb.md"));
        assert_eq!(state.expect("inspect"), ManagedFileState::Missing);
    }

    #[test]
    fn file_with_marker_line_is_managed() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join("kb.md");
        fs::write(&path, render_contents(&TEST_SPEC, "# Old stub")).expect("write file");
        assert_eq!(
            inspect_file(&path).expect("inspect"),
            ManagedFileState::Managed
        );
    }

    #[test]
    fn marker_inside_a_line_does_not_make_it_managed() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join("kb.md");
        fs::write(&path, format!("text {MANAGED_MARKER_LINE}\n")).expect("write file");
        assert_eq!(
            inspect_file(&path).expect("inspect"),
            ManagedFileState::Foreign
        );
    }

    #[test]
    fn non_utf8_file_is_foreign() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join("kb.md");
        fs::write(&path, [0xff, 0xfe, 0x00]).expect("write file");
        assert_eq!(
            inspect_file(&path).expect("inspect"),
            ManagedFileState::Foreign
        );
    }
}
