use std::process::ExitCode;

use camphore_devicepack::Note;
use serde_json::{Value, json};

/// The result of checking a pack or a profile.
pub struct Report {
    pub name: String,
    pub problems: Vec<Note>,
    pub warnings: Vec<Note>,
    /// Parts that have no format yet.
    pub not_checked: Vec<String>,
}

impl Report {
    /// Prints the result and gives the exit code for it.
    pub fn print(&self, as_json: bool) -> ExitCode {
        let is_valid = self.problems.is_empty();
        if as_json {
            let result = json!({
                "valid": is_valid,
                "problems": to_json(&self.problems),
                "warnings": to_json(&self.warnings),
                "notChecked": self.not_checked,
            });
            println!("{result:#}");
        } else {
            self.problems.iter().for_each(|it| println!("error: {it}"));
            self.warnings
                .iter()
                .for_each(|it| println!("warning: {it}"));
            self.not_checked
                .iter()
                .for_each(|it| println!("not checked, no format yet: {it}"));
            let result = if is_valid { "valid" } else { "not valid" };
            println!("{}: {result}", self.name);
        }
        ExitCode::from(u8::from(!is_valid))
    }
}

fn to_json(notes: &[Note]) -> Value {
    notes
        .iter()
        .map(|it| json!({ "file": it.file, "message": it.message }))
        .collect()
}
