use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{ProfileError, Warning};

/// The value of `schema` in the files this version writes.
pub const SCHEMA: &str = "camphore.profile/1";

const SLUG: &str = "^[a-z0-9]+(-[a-z0-9]+)*$";
const VERSION: &str = "^[0-9]+\\.[0-9]+\\.[0-9]+$";
const HASH: &str = "^sha256:[0-9a-f]{64}$";

/// A Camphore tuning profile: taste, never device calibration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Profile {
    /// Format and version of this file.
    #[schemars(extend("const" = SCHEMA))]
    pub schema: String,
    /// Lowercase letters, digits and single hyphens.
    #[schemars(regex(pattern = SLUG))]
    pub id: String,
    #[schemars(length(min = 1))]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// License for sharing this profile, such as CC-BY-4.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// IDs of the device packs this profile was made for. Other devices show a warning.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(inner(regex(pattern = SLUG)))]
    pub target_devices: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires: Option<Requires>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    pub modes: Modes,
    /// SHA-256 hash of each other file in the profile, by path.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("additionalProperties" = { "type": "string", "pattern": HASH }))]
    pub files: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Requires {
    /// Lowest Camphore version that can use this profile, such as 1.0.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = VERSION))]
    pub app_min: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    Full,
}

/// Settings for each camera mode. A mode that is not set keeps the settings of the layer below.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Modes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<Mode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub night: Option<Mode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portrait: Option<Mode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selfie: Option<Mode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<Mode>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Mode {
    /// Pipeline stages by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline: Option<BTreeMap<String, Stage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Stage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Parameters of the stage. This schema does not check them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Map<String, Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Look {
    /// ID of the look. Without it, the look of the layer below stays.
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = SLUG))]
    pub reference: Option<String>,
    /// Blend from 0 (off) to 1 (full).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.0, max = 1.0))]
    pub intensity: Option<f64>,
}

impl Modes {
    fn iter(&self) -> impl Iterator<Item = (&'static str, &Mode)> {
        [
            ("photo", &self.photo),
            ("night", &self.night),
            ("portrait", &self.portrait),
            ("selfie", &self.selfie),
            ("video", &self.video),
        ]
        .into_iter()
        .filter_map(|(name, mode)| Some((name, mode.as_ref()?)))
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = (&'static str, &mut Mode)> {
        [
            ("photo", &mut self.photo),
            ("night", &mut self.night),
            ("portrait", &mut self.portrait),
            ("selfie", &mut self.selfie),
            ("video", &mut self.video),
        ]
        .into_iter()
        .filter_map(|(name, mode)| Some((name, mode.as_mut()?)))
    }
}

impl Profile {
    /// Checks the rules of the JSON Schema that the Rust types do not hold on their own.
    pub(crate) fn check(&self) -> Result<(), ProfileError> {
        let app_min = self.requires.as_ref().and_then(|it| it.app_min.as_ref());
        let looks = self.modes.iter().filter_map(|(_, it)| it.look.as_ref());
        let rules = [
            ("id", is_slug(&self.id)),
            ("name", !self.name.is_empty()),
            (
                "targetDevices",
                self.target_devices.iter().flatten().all(|it| is_slug(it)),
            ),
            ("requires.appMin", app_min.is_none_or(|it| is_version(it))),
            (
                "look.ref",
                looks
                    .filter_map(|it| it.reference.as_ref())
                    .all(|it| is_slug(it)),
            ),
            (
                "files",
                self.files.iter().flatten().all(|(_, it)| is_hash(it)),
            ),
        ];
        match rules.iter().find(|(_, holds)| !holds) {
            Some((key, _)) => Err(ProfileError::Invalid(format!("wrong value in {key}"))),
            None => Ok(()),
        }
    }

    pub(crate) fn clamp(&mut self) -> Vec<Warning> {
        let mut warnings = Vec::new();
        for (name, mode) in self.modes.iter_mut() {
            let Some(intensity) = mode.look.as_mut().and_then(|it| it.intensity.as_mut()) else {
                continue;
            };
            let from = std::mem::replace(intensity, intensity.clamp(0.0, 1.0));
            if from != *intensity {
                warnings.push(Warning::Clamped {
                    key: format!("modes.{name}.look.intensity"),
                    from,
                    to: *intensity,
                });
            }
        }
        warnings
    }
}

fn is_slug(text: &str) -> bool {
    text.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

fn is_version(text: &str) -> bool {
    text.split('.').count() == 3
        && text
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

fn is_hash(text: &str) -> bool {
    text.strip_prefix("sha256:").is_some_and(|hash| {
        hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}
