use std::fmt;

/// Why a profile cannot be used. `Display` gives the detail for developers.
#[derive(Debug, PartialEq)]
pub enum ProfileError {
    NotAProfile(String),
    TooNew(String),
    Invalid(String),
}

impl ProfileError {
    /// A message that can be shown to the user.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::NotAProfile(_) => "This file is not a Camphore profile.",
            Self::TooNew(_) => "This profile needs a newer version of Camphore.",
            Self::Invalid(_) => "This profile has an error and cannot be used.",
        }
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAProfile(schema) => write!(f, "not a profile schema: {schema:?}"),
            Self::TooNew(schema) => write!(f, "unsupported major version: {schema:?}"),
            Self::Invalid(detail) => write!(f, "invalid profile: {detail}"),
        }
    }
}

impl std::error::Error for ProfileError {}

/// Something in a profile that was changed or left out while loading it.
#[derive(Debug, PartialEq)]
pub enum Warning {
    NewerVersion(String),
    UnknownKey(String),
    Clamped { key: String, from: f64, to: f64 },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewerVersion(schema) => write!(f, "made for a newer version: {schema}"),
            Self::UnknownKey(key) => write!(f, "unknown key left out: {key}"),
            Self::Clamped { key, from, to } => write!(f, "{key} changed from {from} to {to}"),
        }
    }
}
