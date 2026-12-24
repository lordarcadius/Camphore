use std::time::{Duration, Instant};

use camphore_profile::Mode;
use serde_json::{Map, Value};

use crate::{Data, Params, PipelineError, Registry, Shot, Stage, StageContext};

/// The stages of one camera mode with their parameters, ready to run.
pub struct Pipeline<'a> {
    steps: Vec<(&'a dyn Stage, Params)>,
    not_available: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Render {
    pub result: Data,
    /// The stages that ran, in this order.
    pub stages: Vec<StageReport>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StageReport {
    pub id: &'static str,
    pub time: Duration,
    /// Set if the output of this stage was asked for.
    pub output: Option<Data>,
}

impl<'a> Pipeline<'a> {
    /// `settings` are the merged layers above the stage defaults, which are added here.
    /// - A stage runs unless `enabled` is false.
    /// - Only a stage that gives the same kind of data as it takes can be switched off.
    pub fn build(registry: &'a Registry, settings: &Mode) -> Result<Self, PipelineError> {
        let mut all = stages_of(&Mode::resolve([&Mode::stage_defaults(), settings]));
        let mut steps = Vec::new();
        for stage in &registry.0 {
            let mut own = all.remove(stage.id()).unwrap_or_default();
            if own["enabled"] == Value::Bool(false) {
                if stage.input() != stage.output() {
                    let message = format!("{} cannot be switched off", stage.id());
                    return Err(PipelineError::Setup(message));
                }
                continue;
            }
            let params = match own["params"].take() {
                Value::Object(params) => Params(params),
                _ => Params::default(),
            };
            steps.push((stage.as_ref(), params));
        }
        let is_missing = |id: &String| registry.0.iter().all(|it| it.id() != id);
        let not_available = stages_of(settings)
            .into_iter()
            .filter(|(id, own)| own["enabled"] != Value::Bool(false) && is_missing(id))
            .map(|(id, _)| id)
            .collect();
        Ok(Self {
            steps,
            not_available,
        })
    }

    /// Stages that the settings use, but that are not in the registry.
    pub fn not_available(&self) -> &[String] {
        &self.not_available
    }

    /// Runs all stages. `Render` gets a copy of the output of each stage that is named in `capture`.
    pub fn run(&self, shot: &Shot, input: Data, capture: &[&str]) -> Result<Render, PipelineError> {
        if let Some((first, _)) = self.steps.first() {
            input.check(first.input()).map_err(PipelineError::Input)?;
        }
        let context = StageContext { shot };
        let mut data = input;
        let mut stages = Vec::new();
        for (stage, params) in &self.steps {
            let id = stage.id();
            let start = Instant::now();
            let output = stage.run(&context, data, params);
            let time = start.elapsed();
            data = output
                .and_then(|it| it.check(stage.output()).map(|()| it))
                .map_err(|message| PipelineError::Stage { stage: id, message })?;
            stages.push(StageReport {
                id,
                time,
                output: capture.contains(&id).then(|| data.clone()),
            });
        }
        Ok(Render {
            result: data,
            stages,
        })
    }
}

/// The settings of each stage by its name.
fn stages_of(mode: &Mode) -> Map<String, Value> {
    match serde_json::to_value(&mode.pipeline) {
        Ok(Value::Object(stages)) => stages,
        _ => Map::new(),
    }
}
