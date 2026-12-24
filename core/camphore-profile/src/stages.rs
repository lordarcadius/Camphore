use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::Warning;

/// Settings of the pipeline stages (PRD 8.2). A stage that is not set keeps the settings of the layer below.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct Stages {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_process: Option<FixedStage<PreProcessParams>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<FixedStage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge: Option<FixedStage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demosaic: Option<FixedStage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denoise: Option<Stage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub white_balance: Option<FixedStage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<Stage<ToneParams>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Stage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens_correction: Option<Stage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Stage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portrait: Option<Stage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<FixedStage>,
}

/// Parameters of a stage that has no schema in `schemas/stages/` yet. They are not checked.
pub type FreeParams = Map<String, Value>;

/// A stage that can be switched off.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields, rename = "Stage_of_{P}")]
pub struct Stage<P = FreeParams> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<P>,
}

/// A stage that always runs, because the next one cannot use its input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields, rename = "FixedStage_of_{P}")]
pub struct FixedStage<P = FreeParams> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<P>,
}

/// Parameters of the stage `preProcess`: from the numbers of the sensor to linear light.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct PreProcessParams {
    /// Searches for broken pixels. A pixel counts as broken if it is brighter or darker than all its neighbors of the same color by more than this part of the range from black to white. 1 searches for none. Pixels that the phone or the device pack lists as broken are always corrected.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.0, max = 1.0), extend("default" = 1.0, "x-unit" = "none"))]
    pub defect_threshold: Option<f64>,
}

/// Parameters of the stage `tone`: exposure and tone curve.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(deny_unknown_fields)]
pub struct ToneParams {
    /// Makes the whole image brighter or darker before the tone curve.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = -3.0, max = 3.0), extend("default" = 0.0, "x-unit" = "EV"))]
    pub exposure_bias: Option<f64>,
    /// Makes shadows brighter. 0 leaves them as they are, 1 is the strongest lift: 2 EV for the deepest shadows, less for brighter ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.0, max = 1.0), extend("default" = 0.0, "x-unit" = "none"))]
    pub shadow_lift: Option<f64>,
    /// Compresses highlights before they clip. 0 clips them hard, 1 is the softest transition to white. It has an effect only if the exposure is raised.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.0, max = 1.0), extend("default" = 0.0, "x-unit" = "none"))]
    pub highlight_rolloff: Option<f64>,
}

/// The JSON Schemas of the stage parameters, as committed in `schemas/stages/`, by the name of the stage.
pub fn stage_schemas() -> [(&'static str, Value); 2] {
    [
        (
            "preProcess",
            schemars::schema_for!(PreProcessParams).to_value(),
        ),
        ("tone", schemars::schema_for!(ToneParams).to_value()),
    ]
}

impl Stages {
    /// The default of every parameter that has a schema.
    pub(crate) fn defaults() -> Self {
        let stages: Map<String, Value> = stage_schemas()
            .into_iter()
            .map(|(stage, schema)| {
                let params: Map<String, Value> = schema["properties"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(key, param)| (key.clone(), param["default"].clone()))
                    .collect();
                (stage.to_owned(), json!({ "params": params }))
            })
            .collect();
        serde_json::from_value(Value::Object(stages))
            .expect("defaults have the type of the parameter")
    }

    /// Moves every number that is outside the range in its schema to the nearest limit.
    pub(crate) fn clamp(&mut self, path: &str) -> Vec<Warning> {
        let mut warnings = Vec::new();
        let mut stages = self.to_value();
        for (stage, schema) in stage_schemas() {
            let params = stages.pointer_mut(&format!("/{stage}/params"));
            for (key, value) in params.and_then(Value::as_object_mut).into_iter().flatten() {
                let limit = |name| schema["properties"][key][name].as_f64();
                let Some(from) = value.as_f64() else {
                    continue;
                };
                let to = from
                    .max(limit("minimum").unwrap_or(from))
                    .min(limit("maximum").unwrap_or(from));
                if from != to {
                    *value = json!(to);
                    let key = format!("{path}.{stage}.params.{key}");
                    warnings.push(Warning::Clamped { key, from, to });
                }
            }
        }
        *self = serde_json::from_value(stages).expect("a clamped number keeps its type");
        warnings
    }

    /// Paths of the parameters that have no schema yet.
    pub(crate) fn not_checked(&self, path: &str) -> Vec<String> {
        let has_schema = |stage: &str| stage_schemas().iter().any(|(it, _)| *it == stage);
        let stages = self.to_value();
        let stages = stages.as_object().into_iter().flatten();
        stages
            .filter(|(stage, settings)| settings.get("params").is_some() && !has_schema(stage))
            .map(|(stage, _)| format!("{path}.{stage}.params"))
            .collect()
    }

    fn to_value(&self) -> Value {
        serde_json::to_value(self).expect("stages have only string keys")
    }
}
