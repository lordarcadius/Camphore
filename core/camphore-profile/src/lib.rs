//! Tuning profiles: the data model of `profile.json`, its JSON Schema and its loader (PRD 17).
//!
//! A stage has checked parameters if it has a schema in `schemas/stages/`. The loader lists the others as not checked.

mod error;
pub mod format;
mod model;
mod resolve;
mod stages;

pub use error::{ProfileError, Warning};
pub use model::{Look, Mode, Modes, Profile, Requires, SCHEMA, Scope};
pub use stages::{
    FixedStage, FreeParams, PreProcessParams, Stage, Stages, ToneParams, stage_schemas,
};

use format::{Document, FormatVersion};

#[derive(Debug)]
pub struct Loaded {
    pub profile: Profile,
    pub warnings: Vec<Warning>,
    /// Paths of the parameters that have no schema yet.
    pub not_checked: Vec<String>,
}

impl Profile {
    /// Reads `profile.json`.
    /// - An unknown key is an error, but only a warning in a file with a newer minor version.
    /// - A repeated key is an error.
    /// - A number outside its range is moved to the nearest limit and reported.
    /// - Keys that are not set stay `None`, so that layers can be merged later.
    pub fn from_json(bytes: &[u8]) -> Result<Loaded, ProfileError> {
        let file = Document::parse(bytes).map_err(ProfileError::Invalid)?;
        let Some(schema) = file.schema() else {
            return Err(ProfileError::Invalid("no schema".to_owned()));
        };
        let is_newer = match FormatVersion::of(schema, "camphore.profile") {
            FormatVersion::Current => false,
            FormatVersion::NewerMinor => true,
            FormatVersion::NewerMajor => return Err(ProfileError::TooNew(schema.to_owned())),
            FormatVersion::OtherFormat => return Err(ProfileError::NotAProfile(schema.to_owned())),
        };
        let (mut profile, unknown) = file.read::<Profile>().map_err(ProfileError::Invalid)?;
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
        Ok(Loaded {
            not_checked: profile.not_checked(),
            profile,
            warnings,
        })
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a profile has only string keys")
    }
}

/// The JSON Schema of `profile.json`, as committed in `schemas/profile.schema.json`.
pub fn json_schema() -> serde_json::Value {
    schemars::schema_for!(Profile).to_value()
}

#[cfg(test)]
mod tests;
