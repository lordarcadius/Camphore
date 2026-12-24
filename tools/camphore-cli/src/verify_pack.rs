use std::fs;
use std::path::Path;

use camphore_devicepack::{DevicePack, DevicePackError, Files, Note};

use crate::report::Report;

/// Checks the device pack in `folder`.
pub fn run(folder: &Path) -> Result<Report, String> {
    let cannot_read = |error: std::io::Error| format!("Cannot read {}: {error}", folder.display());
    let name = folder.canonicalize().map_err(cannot_read)?;
    let name = name.file_name().unwrap_or_default().to_string_lossy();
    let mut files = Files::new();
    let mut problems = Vec::new();
    read_folder(folder, "", &mut files, &mut problems).map_err(cannot_read)?;

    let mut warnings = Vec::new();
    let mut not_checked = Vec::new();
    match DevicePack::load(&name, &files) {
        Ok(loaded) => {
            warnings = loaded.warnings;
            not_checked = loaded.not_checked;
        }
        Err(DevicePackError::Invalid(found)) => problems.extend(found),
        Err(error) => problems.push(Note {
            file: "device.json".to_owned(),
            message: error.to_string(),
        }),
    }

    Ok(Report {
        name: name.into_owned(),
        problems,
        warnings,
        not_checked,
    })
}

/// Reads every file below `folder`. A symbolic link is a problem, because it can lead out of the pack.
fn read_folder(
    folder: &Path,
    prefix: &str,
    files: &mut Files,
    problems: &mut Vec<Note>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            problems.push(Note {
                file: path,
                message: "a pack cannot have symbolic links".to_owned(),
            });
        } else if kind.is_dir() {
            read_folder(&entry.path(), &format!("{path}/"), files, problems)?;
        } else {
            files.insert(path, fs::read(entry.path())?);
        }
    }
    Ok(())
}
