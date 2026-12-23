use std::fmt;

/// One thing in a pack that is wrong or that was left out, with the file it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub file: String,
    pub message: String,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

/// Why a device pack cannot be used. `Display` gives the detail for developers.
#[derive(Debug, PartialEq, Eq)]
pub enum DevicePackError {
    NotAPack(String),
    TooNew(String),
    /// Every problem of the pack, not only the first.
    Invalid(Vec<Note>),
}

impl DevicePackError {
    /// A message that can be shown to the user.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::NotAPack(_) => "This is not a Camphore device pack.",
            Self::TooNew(_) => "This device pack needs a newer version of Camphore.",
            Self::Invalid(_) => "This device pack has errors and cannot be used.",
        }
    }
}

impl fmt::Display for DevicePackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAPack(schema) => write!(f, "not a device pack schema: {schema:?}"),
            Self::TooNew(schema) => write!(f, "unsupported major version: {schema:?}"),
            Self::Invalid(problems) => {
                let lines: Vec<String> = problems.iter().map(Note::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
        }
    }
}

impl std::error::Error for DevicePackError {}
