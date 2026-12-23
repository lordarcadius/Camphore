use std::fs;
use std::path::Path;
use std::process::ExitCode;

use camphore_devicepack::{DevicePack, DevicePackError, Files, Note};
use serde_json::{Value, json};

/// Checks the device pack in `folder` and prints the result.
pub fn run(folder: &Path, as_json: bool) -> Result<ExitCode, String> {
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

    if as_json {
        let list = |notes: &[Note]| -> Value {
            notes
                .iter()
                .map(|it| json!({ "file": it.file, "message": it.message }))
                .collect()
        };
        let result = json!({
            "valid": problems.is_empty(),
            "problems": list(&problems),
            "warnings": list(&warnings),
            "notChecked": not_checked,
        });
        println!("{result:#}");
    } else {
        problems.iter().for_each(|it| println!("error: {it}"));
        warnings.iter().for_each(|it| println!("warning: {it}"));
        not_checked
            .iter()
            .for_each(|it| println!("not checked, no format yet: {it}"));
        let result = if problems.is_empty() {
            "valid"
        } else {
            "not valid"
        };
        println!("{name}: {result}");
    }
    Ok(ExitCode::from(u8::from(!problems.is_empty())))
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
