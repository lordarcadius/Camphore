//! Tuning profiles: the data model of `profile.json`, its JSON Schema and its loader (PRD 17).
//!
//! The names and parameters of pipeline stages are kept as they are and not checked. That needs
//! the stage schemas (TUNE-002).

mod error;
mod model;
mod strict;

pub use error::{ProfileError, Warning};
pub use model::{Look, Mode, Modes, Profile, Requires, SCHEMA, Scope, Stage};

use serde_ignored::Path;
use serde_json::Value;
use strict::{UniqueKeys, find_other_type};

#[derive(Debug)]
pub struct Loaded {
    pub profile: Profile,
    pub warnings: Vec<Warning>,
}

impl Profile {
    /// Reads `profile.json`.
    /// - An unknown key is an error, but only a warning in a file with a newer minor version.
    /// - A repeated key is an error.
    /// - A look intensity outside its range is moved to the nearest limit and reported.
    /// - Keys that are not set stay `None`, so that layers can be merged later.
    pub fn from_json(bytes: &[u8]) -> Result<Loaded, ProfileError> {
        let invalid = |error: serde_json::Error| ProfileError::Invalid(error.to_string());
        let text = std::str::from_utf8(bytes).map_err(|e| ProfileError::Invalid(e.to_string()))?;
        let UniqueKeys(file) = serde_json::from_str(text).map_err(invalid)?;
        let Some(schema) = file.get("schema").and_then(Value::as_str) else {
            return Err(ProfileError::Invalid("no schema".to_owned()));
        };
        let is_newer = is_newer_minor(schema)?;

        let mut unknown = Vec::new();
        let mut json = serde_json::Deserializer::from_str(text);
        let mut profile: Profile =
            serde_ignored::deserialize(&mut json, |path| unknown.push(key_path(&path)))
                .map_err(invalid)?;
        let loaded = serde_json::to_value(&profile).map_err(invalid)?;
        if let Some(key) = find_other_type(&file, &loaded) {
            return Err(ProfileError::Invalid(format!("wrong type of {key}")));
        }
        profile.check()?;

        let mut warnings = Vec::new();
        if is_newer {
            warnings.push(Warning::NewerVersion(schema.to_owned()));
            warnings.extend(unknown.into_iter().map(Warning::UnknownKey));
            profile.schema = SCHEMA.to_owned();
        } else if !unknown.is_empty() {
            let keys = unknown.join(", ");
            return Err(ProfileError::Invalid(format!("unknown keys: {keys}")));
        }
        warnings.extend(profile.clamp());
        Ok(Loaded { profile, warnings })
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a profile has only string keys")
    }
}

/// The JSON Schema of `profile.json`, as committed in `schemas/profile.schema.json`.
pub fn json_schema() -> serde_json::Value {
    schemars::schema_for!(Profile).to_value()
}

/// Version 1.0 is written as `/1`, and a later minor version as `/1.1`.
fn is_newer_minor(schema: &str) -> Result<bool, ProfileError> {
    if schema == SCHEMA {
        return Ok(false);
    }
    let not_a_profile = || ProfileError::NotAProfile(schema.to_owned());
    let version = schema
        .strip_prefix("camphore.profile/")
        .ok_or_else(not_a_profile)?;
    let (major, minor) = match version.split_once('.') {
        Some((major, minor)) => (major, Some(minor)),
        None => (version, None),
    };
    let is_number = |text: &str| {
        !text.starts_with('0') && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
    };
    if !is_number(major) || !minor.is_none_or(is_number) {
        return Err(not_a_profile());
    }
    if major == "1" {
        Ok(true)
    } else {
        Err(ProfileError::TooNew(schema.to_owned()))
    }
}

/// The path without the marks that `serde_ignored` adds for optional values.
fn key_path(path: &Path) -> String {
    match path {
        Path::Root => String::new(),
        Path::Seq { parent, index } => join(parent, &index.to_string()),
        Path::Map { parent, key } => join(parent, key),
        Path::Some { parent }
        | Path::NewtypeStruct { parent }
        | Path::NewtypeVariant { parent } => key_path(parent),
    }
}

fn join(parent: &Path, key: &str) -> String {
    match key_path(parent) {
        path if path.is_empty() => key.to_owned(),
        path => format!("{path}.{key}"),
    }
}

#[cfg(test)]
mod tests;
