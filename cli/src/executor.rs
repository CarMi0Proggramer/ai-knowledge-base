use crate::block::{self, BlockError};
use crate::error::ExecutorError;
use crate::plan::{Action, Plan, PlannedFile};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

const BACKUP_SUFFIX: &str = ".kb-bak";
const TEMPORARY_SUFFIX: &str = ".kb-tmp";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ApplyReport {
    pub applied: Vec<String>,
    pub backups_created: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActionOutcome {
    Changed,
    Unchanged,
}

pub fn apply(plan: &Plan) -> Result<ApplyReport, ExecutorError> {
    validate(plan)?;

    let mut report = ApplyReport::default();
    for action in plan.actions() {
        let outcome = apply_action(action, &mut report.backups_created)?;
        if outcome == ActionOutcome::Changed {
            report.applied.push(action.to_string());
        }
    }
    Ok(report)
}

pub fn validate(plan: &Plan) -> Result<(), ExecutorError> {
    for action in plan.actions() {
        match action {
            Action::UpsertBlock { path, .. } | Action::RemoveBlock { path } => {
                file_name_of(path)?;
                read_block_file(path)?;
            }
            Action::WriteFile { path, .. } | Action::RemoveFile { path } => {
                file_name_of(path)?;
            }
            Action::CopyDir { from_files, to } => {
                for planned_file in from_files {
                    ensure_stays_inside_destination(&planned_file.relative_path)?;
                    file_name_of(&to.join(&planned_file.relative_path))?;
                }
            }
            Action::RemoveDir { .. } | Action::RemoveDirIfEmpty { .. } => {}
        }
    }
    Ok(())
}

fn ensure_stays_inside_destination(relative_path: &Path) -> Result<(), ExecutorError> {
    let is_safe = !relative_path.as_os_str().is_empty()
        && relative_path
            .components()
            .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));

    if is_safe {
        Ok(())
    } else {
        Err(ExecutorError::UnsafeRelativePath {
            path: relative_path.to_owned(),
        })
    }
}

fn apply_action(
    action: &Action,
    backups_created: &mut Vec<PathBuf>,
) -> Result<ActionOutcome, ExecutorError> {
    match action {
        Action::WriteFile { path, contents } => write_if_changed(path, contents),
        Action::CopyDir { from_files, to } => copy_files(from_files, to),
        Action::UpsertBlock { path, body } => upsert_block_in_file(path, body, backups_created),
        Action::RemoveBlock { path } => remove_block_from_file(path, backups_created),
        Action::RemoveDir { path } => remove_directory(path),
        Action::RemoveFile { path } => remove_file(path),
        Action::RemoveDirIfEmpty { path } => remove_directory_if_empty(path),
    }
}

fn copy_files(from_files: &[PlannedFile], to: &Path) -> Result<ActionOutcome, ExecutorError> {
    let mut outcome = ActionOutcome::Unchanged;
    for planned_file in from_files {
        let destination = to.join(&planned_file.relative_path);
        if write_if_changed(&destination, &planned_file.bytes)? == ActionOutcome::Changed {
            outcome = ActionOutcome::Changed;
        }
    }
    Ok(outcome)
}

fn upsert_block_in_file(
    path: &Path,
    body: &str,
    backups_created: &mut Vec<PathBuf>,
) -> Result<ActionOutcome, ExecutorError> {
    let existing_text = read_block_file(path)?;
    let updated_text = block::upsert_block(existing_text.as_deref().unwrap_or_default(), body)
        .map_err(corrupt_block_at(path))?;

    if existing_text.as_deref() == Some(updated_text.as_str()) {
        return Ok(ActionOutcome::Unchanged);
    }
    if existing_text.is_some() {
        create_backup_once(path, backups_created)?;
    }
    write_atomically(path, updated_text.as_bytes())?;
    Ok(ActionOutcome::Changed)
}

fn remove_block_from_file(
    path: &Path,
    backups_created: &mut Vec<PathBuf>,
) -> Result<ActionOutcome, ExecutorError> {
    let Some(existing_text) = read_block_file(path)? else {
        return Ok(ActionOutcome::Unchanged);
    };
    let remaining_text = block::remove_block(&existing_text).map_err(corrupt_block_at(path))?;

    if remaining_text == existing_text {
        return Ok(ActionOutcome::Unchanged);
    }
    if remaining_text.trim().is_empty() {
        fs::remove_file(path).map_err(io_error_at(path))?;
    } else {
        create_backup_once(path, backups_created)?;
        write_atomically(path, remaining_text.as_bytes())?;
    }
    Ok(ActionOutcome::Changed)
}

fn remove_directory(path: &Path) -> Result<ActionOutcome, ExecutorError> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(ActionOutcome::Changed),
        Err(io_failure) if io_failure.kind() == io::ErrorKind::NotFound => {
            Ok(ActionOutcome::Unchanged)
        }
        Err(io_failure) => Err(io_error_at(path)(io_failure)),
    }
}

fn remove_file(path: &Path) -> Result<ActionOutcome, ExecutorError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(ActionOutcome::Changed),
        Err(io_failure) if io_failure.kind() == io::ErrorKind::NotFound => {
            Ok(ActionOutcome::Unchanged)
        }
        Err(io_failure) => Err(io_error_at(path)(io_failure)),
    }
}

fn remove_directory_if_empty(path: &Path) -> Result<ActionOutcome, ExecutorError> {
    match fs::remove_dir(path) {
        Ok(()) => Ok(ActionOutcome::Changed),
        Err(io_failure)
            if matches!(
                io_failure.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Ok(ActionOutcome::Unchanged)
        }
        Err(io_failure) => Err(io_error_at(path)(io_failure)),
    }
}

fn read_block_file(path: &Path) -> Result<Option<String>, ExecutorError> {
    let Some(bytes) = read_existing_bytes(path)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|_| ExecutorError::NotUtf8 {
        path: path.to_owned(),
    })?;
    block::find_block(&text).map_err(corrupt_block_at(path))?;
    Ok(Some(text))
}

fn read_existing_bytes(path: &Path) -> Result<Option<Vec<u8>>, ExecutorError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(io_failure) if io_failure.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(io_failure) => Err(io_error_at(path)(io_failure)),
    }
}

fn write_if_changed(path: &Path, contents: &[u8]) -> Result<ActionOutcome, ExecutorError> {
    if read_existing_bytes(path)?.as_deref() == Some(contents) {
        return Ok(ActionOutcome::Unchanged);
    }
    write_atomically(path, contents)?;
    Ok(ActionOutcome::Changed)
}

pub fn backup_path(path: &Path) -> Result<PathBuf, ExecutorError> {
    with_suffix(path, BACKUP_SUFFIX)
}

fn create_backup_once(
    path: &Path,
    backups_created: &mut Vec<PathBuf>,
) -> Result<(), ExecutorError> {
    let backup = backup_path(path)?;
    if backup.try_exists().map_err(io_error_at(&backup))? {
        return Ok(());
    }
    fs::copy(path, &backup).map_err(io_error_at(&backup))?;
    backups_created.push(backup);
    Ok(())
}

fn write_atomically(path: &Path, contents: &[u8]) -> Result<(), ExecutorError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error_at(parent))?;
    }
    let existing_permissions = match fs::metadata(path) {
        Ok(metadata) => Some(metadata.permissions()),
        Err(io_failure) if io_failure.kind() == io::ErrorKind::NotFound => None,
        Err(io_failure) => return Err(io_error_at(path)(io_failure)),
    };

    let temporary_path = with_suffix(path, TEMPORARY_SUFFIX)?;
    fs::write(&temporary_path, contents).map_err(io_error_at(&temporary_path))?;
    if let Some(permissions) = existing_permissions {
        fs::set_permissions(&temporary_path, permissions).map_err(io_error_at(&temporary_path))?;
    }
    fs::rename(&temporary_path, path).map_err(io_error_at(path))
}

fn with_suffix(path: &Path, suffix: &str) -> Result<PathBuf, ExecutorError> {
    let mut file_name = file_name_of(path)?.to_os_string();
    file_name.push(suffix);
    Ok(path.with_file_name(file_name))
}

fn file_name_of(path: &Path) -> Result<&OsStr, ExecutorError> {
    let last_segment = path
        .as_os_str()
        .as_encoded_bytes()
        .rsplit(|byte| std::path::is_separator(char::from(*byte)))
        .next();
    let ends_in_file_name = !matches!(last_segment, None | Some(b"" | b"." | b".."));

    match path.file_name() {
        Some(file_name) if ends_in_file_name => Ok(file_name),
        _ => Err(ExecutorError::PathHasNoFileName {
            path: path.to_owned(),
        }),
    }
}

fn io_error_at(path: &Path) -> impl FnOnce(io::Error) -> ExecutorError {
    let path = path.to_owned();
    move |source| ExecutorError::Io { path, source }
}

fn corrupt_block_at(path: &Path) -> impl FnOnce(BlockError) -> ExecutorError {
    let path = path.to_owned();
    move |source| ExecutorError::CorruptBlock { path, source }
}
