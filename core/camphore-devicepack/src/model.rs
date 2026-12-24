use std::collections::BTreeMap;

use camphore_profile::format::{HASH, SLUG, VERSION, is_hash, is_slug, is_version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// ID of the pack for every phone that has no pack of its own.
pub(crate) const GENERIC: &str = "generic";

const MIN_ZOOM_RATIO: f64 = 0.1;
const MAX_ZOOM_RATIO: f64 = 100.0;
const MIN_TEMPERATURE_K: f64 = 1000.0;
const MAX_TEMPERATURE_K: f64 = 25000.0;

/// XYZ of the D50 white point, which PRD 9.1 uses for the calibrated colors.
const D50_WHITE: [f64; 3] = [0.9642, 1.0, 0.8249];
const WHITE_TOLERANCE: f64 = 0.02;

/// `device.json`: which phone a device pack is for. Its version counts for every file of the pack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(
    deny_unknown_fields,
    extend(
        "if" = { "properties": { "id": { "const": GENERIC } }, "required": ["id"] },
        "then" = { "properties": { "match": { "type": "null" }, "cameraFingerprints": { "type": "null" } } },
        "else" = { "properties": { "match": { "type": "array" } }, "required": ["match"] }
    )
)]
pub struct Device {
    /// Format and version of this pack.
    #[schemars(extend("const" = "camphore.device-pack/1"))]
    pub schema: String,
    /// The name of the pack's folder.
    #[schemars(regex(pattern = SLUG))]
    pub id: String,
    #[schemars(length(min = 1))]
    pub name: String,
    /// Version of the pack itself, such as 1.0.0.
    #[schemars(regex(pattern = VERSION))]
    pub version: String,
    pub status: Status,
    #[schemars(length(min = 1), inner(length(min = 1)))]
    pub maintainers: Vec<String>,
    pub requires: Requires,
    /// The phones this pack is for. One match is enough. Only the pack `generic` has none.
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub matches: Option<Vec<DeviceMatch>>,
    /// Camera fingerprints of these phones (ADR 0009). Without the right one, only the profiles of this pack are used.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1), inner(regex(pattern = HASH)))]
    pub camera_fingerprints: Option<Vec<String>>,
}

/// How far the work on a pack is (PRD 16.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Experimental,
    Calibrated,
    Tuned,
    Verified,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Requires {
    /// Lowest Camphore version that can use this pack, such as 1.0.0.
    #[schemars(regex(pattern = VERSION))]
    pub app_min: String,
}

/// Values of `android.os.Build`, as in the capability report. A missing value matches every phone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct DeviceMatch {
    #[schemars(length(min = 1))]
    pub manufacturer: String,
    #[schemars(length(min = 1))]
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub product: Option<String>,
}

/// `capabilities.json`: what the probe found. A missing flag means that nobody has tested it.
/// The capability report of the running phone always wins.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Capabilities {
    /// Two rear lenses can stream at the same time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physical_streams: Option<bool>,
    /// Flags of each lens, by the name of its file in `lenses/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lenses: Option<BTreeMap<String, LensCapabilities>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct LensCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binned_raw: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_resolution_raw: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_sensor: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ois_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ten_bit_video: Option<bool>,
}

/// `lenses/<lens>.json`: one lens of the phone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Lens {
    /// Camera2 ID of the camera to open.
    #[schemars(length(min = 1))]
    pub camera_id: String,
    /// Camera2 ID of the lens, if it is a physical camera behind `cameraId`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub physical_camera_id: Option<String>,
    /// Zoom ratio at which this lens fills the frame without a crop. It is 1 for the main lens and for the front camera.
    #[schemars(range(min = MIN_ZOOM_RATIO, max = MAX_ZOOM_RATIO))]
    pub zoom_ratio: f64,
}

/// `calibration/color/<lens>.json`: colors of one lens, measured under two lights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct ColorCalibration {
    /// The light with the lower color temperature comes first.
    pub illuminants: [Illuminant; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Illuminant {
    /// Correlated color temperature of the light in kelvin.
    #[schemars(range(min = MIN_TEMPERATURE_K, max = MAX_TEMPERATURE_K))]
    pub temperature_k: f64,
    /// Turns camera RGB, after white balance, into CIE XYZ with a D50 white point.
    /// The rows are X, Y and Z, the columns are R, G and B. White stays white, so the rows add up to 0.9642, 1 and 0.8249.
    /// Android calls this the forward matrix.
    pub forward_matrix: [[f64; 3]; 3],
}

/// A file of the pack that the loader checks.
pub(crate) trait PackFile {
    /// Names each rule that the content breaks.
    fn broken_rules(&self) -> Vec<String>;
}

fn list(rules: &[(bool, &str)]) -> Vec<String> {
    let broken = rules.iter().filter(|(holds, _)| !holds);
    broken.map(|(_, rule)| (*rule).to_owned()).collect()
}

fn is_set(text: &Option<String>) -> bool {
    text.as_ref().is_none_or(|it| !it.is_empty())
}

impl PackFile for Device {
    fn broken_rules(&self) -> Vec<String> {
        let maintainers = &self.maintainers;
        let is_generic = self.id == GENERIC;
        let (matches, fingerprints) = (&self.matches, &self.camera_fingerprints);
        let has_empty_match = matches.iter().flatten().any(|it| {
            it.manufacturer.is_empty()
                || it.model.is_empty()
                || !is_set(&it.device)
                || !is_set(&it.product)
        });
        list(&[
            (
                is_slug(&self.id),
                "id must have only lowercase letters, digits and single hyphens",
            ),
            (!self.name.is_empty(), "name is empty"),
            (is_version(&self.version), "version must look like 1.0.0"),
            (
                !maintainers.is_empty() && maintainers.iter().all(|it| !it.is_empty()),
                "maintainers must name at least one person, and no name can be empty",
            ),
            (
                is_version(&self.requires.app_min),
                "requires.appMin must look like 1.0.0",
            ),
            (is_generic || matches.is_some(), "match is missing"),
            (
                !is_generic || (matches.is_none() && fingerprints.is_none()),
                "the generic pack cannot have match or cameraFingerprints",
            ),
            (
                matches.as_ref().is_none_or(|it| !it.is_empty()),
                "match is empty",
            ),
            (!has_empty_match, "match has an empty value"),
            (
                fingerprints
                    .as_ref()
                    .is_none_or(|it| !it.is_empty() && it.iter().all(|hash| is_hash(hash))),
                "cameraFingerprints must have only values such as sha256: with 64 hex digits, and at least one",
            ),
        ])
    }
}

impl PackFile for Capabilities {
    fn broken_rules(&self) -> Vec<String> {
        Vec::new()
    }
}

impl PackFile for Lens {
    fn broken_rules(&self) -> Vec<String> {
        list(&[
            (!self.camera_id.is_empty(), "cameraId is empty"),
            (
                is_set(&self.physical_camera_id),
                "physicalCameraId is empty",
            ),
            (
                (MIN_ZOOM_RATIO..=MAX_ZOOM_RATIO).contains(&self.zoom_ratio),
                "zoomRatio must be from 0.1 to 100",
            ),
        ])
    }
}

impl PackFile for ColorCalibration {
    fn broken_rules(&self) -> Vec<String> {
        let [first, second] = &self.illuminants;
        let range = MIN_TEMPERATURE_K..=MAX_TEMPERATURE_K;
        list(&[
            (
                range.contains(&first.temperature_k) && range.contains(&second.temperature_k),
                "temperatureK must be from 1000 to 25000",
            ),
            (
                first.temperature_k < second.temperature_k,
                "the light with the lower temperatureK must come first",
            ),
            (
                first.keeps_white() && second.keeps_white(),
                "the rows of forwardMatrix must add up to 0.9642, 1 and 0.8249",
            ),
        ])
    }
}

impl Illuminant {
    fn keeps_white(&self) -> bool {
        let sums = self
            .forward_matrix
            .iter()
            .map(|row| row.iter().sum::<f64>());
        sums.zip(D50_WHITE)
            .all(|(sum, white)| (sum - white).abs() <= WHITE_TOLERANCE)
    }
}
