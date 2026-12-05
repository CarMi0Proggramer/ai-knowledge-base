use super::MANAGED_MARKER_FILE;
use crate::error::SkillsError;
use crate::plan::PlannedFile;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestinationState {
    Missing,
    Foreign,
    UpToDate,
    Outdated,
}

type FileTree = BTreeMap<PathBuf, Vec<u8>>;

pub fn inspect_destination(
    destination: &Path,
    planned_files: &[PlannedFile],
) -> Result<DestinationState, SkillsError> {
    let Some(metadata) = metadata_if_exists(destination)? else {
        return Ok(DestinationState::Missing);
    };
    if !metadata.is_dir() || !has_marker(destination)? {
        return Ok(DestinationState::Foreign);
    }

    let planned_tree: FileTree = planned_files
        .iter()
        .map(|planned_file| {
            (
                planned_file.relative_path.clone(),
                planned_file.bytes.clone(),
            )
        })
        .collect();
    let mut installed_tree = FileTree::new();
    let only_regular_files = read_tree(destination, destination, &mut installed_tree)?;

    if only_regular_files && installed_tree == planned_tree {
        Ok(DestinationState::UpToDate)
    } else {
        Ok(DestinationState::Outdated)
    }
}

pub(super) fn has_marker(destination: &Path) -> Result<bool, SkillsError> {
    let marker = destination.join(MANAGED_MARKER_FILE);
    Ok(metadata_if_exists(&marker)?.is_some_and(|metadata| metadata.is_file()))
}

fn read_tree(root: &Path, directory: &Path, tree: &mut FileTree) -> Result<bool, SkillsError> {
    let mut only_regular_files = true;
    for entry in fs::read_dir(directory).map_err(inspect_error_at(directory))? {
        let path = entry.map_err(inspect_error_at(directory))?.path();
        let file_type = fs::symlink_metadata(&path)
            .map_err(inspect_error_at(&path))?
            .file_type();

        if file_type.is_dir() {
            only_regular_files &= read_tree(root, &path, tree)?;
        } else if file_type.is_file() {
            let bytes = fs::read(&path).map_err(inspect_error_at(&path))?;
            let relative_path = path.strip_prefix(root).unwrap_or(&path).to_owned();
            tree.insert(relative_path, bytes);
        } else {
            only_regular_files = false;
        }
    }
    Ok(only_regular_files)
}

pub(super) fn metadata_if_exists(path: &Path) -> Result<Option<fs::Metadata>, SkillsError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(io_failure) if io_failure.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(io_failure) => Err(inspect_error_at(path)(io_failure)),
    }
}

pub(super) fn inspect_error_at(path: &Path) -> impl FnOnce(io::Error) -> SkillsError {
    let path = path.to_owned();
    move |source| SkillsError::Inspect { path, source }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn planned(relative_path: &str, text: &str) -> PlannedFile {
        PlannedFile {
            relative_path: PathBuf::from(relative_path),
            bytes: text.as_bytes().to_vec(),
        }
    }

    fn managed_files() -> Vec<PlannedFile> {
        vec![
            planned("SKILL.md", "skill"),
            planned("docs/extra.md", "extra"),
            planned(MANAGED_MARKER_FILE, ""),
        ]
    }

    fn write_files(destination: &Path, files: &[PlannedFile]) {
        for planned_file in files {
            let path = destination.join(&planned_file.relative_path);
            fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
            fs::write(path, &planned_file.bytes).expect("write file");
        }
    }

    #[test]
    fn missing_folder_is_missing() {
        let root = TempDir::new().expect("temporary directory");
        let state = inspect_destination(&root.path().join("skill"), &managed_files());
        assert_eq!(state.expect("inspect"), DestinationState::Missing);
    }

    #[test]
    fn folder_without_marker_is_foreign() {
        let root = TempDir::new().expect("temporary directory");
        write_files(root.path(), &[planned("SKILL.md", "skill")]);
        let state = inspect_destination(root.path(), &managed_files());
        assert_eq!(state.expect("inspect"), DestinationState::Foreign);
    }

    #[test]
    fn file_in_place_of_folder_is_foreign() {
        let root = TempDir::new().expect("temporary directory");
        let destination = root.path().join("skill");
        fs::write(&destination, "not a folder").expect("write file");
        let state = inspect_destination(&destination, &managed_files());
        assert_eq!(state.expect("inspect"), DestinationState::Foreign);
    }

    #[test]
    fn managed_folder_with_same_files_is_up_to_date() {
        let root = TempDir::new().expect("temporary directory");
        write_files(root.path(), &managed_files());
        let state = inspect_destination(root.path(), &managed_files());
        assert_eq!(state.expect("inspect"), DestinationState::UpToDate);
    }

    #[test]
    fn managed_folder_with_extra_or_changed_files_is_outdated() {
        let extra = TempDir::new().expect("temporary directory");
        write_files(extra.path(), &managed_files());
        write_files(extra.path(), &[planned("old.md", "obsolete")]);

        let changed = TempDir::new().expect("temporary directory");
        write_files(changed.path(), &managed_files());
        write_files(changed.path(), &[planned("SKILL.md", "edited")]);

        for root in [extra, changed] {
            let state = inspect_destination(root.path(), &managed_files());
            assert_eq!(state.expect("inspect"), DestinationState::Outdated);
        }
    }
}
