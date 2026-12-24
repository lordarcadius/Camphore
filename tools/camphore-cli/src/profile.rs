use std::fs;
use std::path::Path;

use camphore_devicepack::Note;
use camphore_profile::Profile;

use crate::report::Report;

/// Checks a `profile.json`.
pub fn validate(file: &Path) -> Result<Report, String> {
    let bytes =
        fs::read(file).map_err(|error| format!("Cannot read {}: {error}", file.display()))?;
    let name = file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let note = |message: String| Note {
        file: name.clone(),
        message,
    };
    let mut report = Report {
        name: name.clone(),
        problems: Vec::new(),
        warnings: Vec::new(),
        not_checked: Vec::new(),
    };
    match Profile::from_json(&bytes) {
        Ok(loaded) => {
            report.warnings = loaded
                .warnings
                .iter()
                .map(|it| note(it.to_string()))
                .collect();
            report.not_checked = loaded
                .profile
                .modes
                .iter()
                .filter(|(_, mode)| mode.pipeline.is_some())
                .map(|(mode, _)| format!("modes.{mode}.pipeline"))
                .collect();
        }
        Err(error) => report.problems.push(note(error.to_string())),
    }
    Ok(report)
}
