use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::{
    BilinearDemosaic, Data, GlobalTone, Kind, MeanMerge, PipelineError, PreProcess, Shot,
    WhiteBalance,
};

/// One step of the pipeline. The same input and parameters must always give the same output.
pub trait Stage: Send + Sync {
    /// Its name in a profile, such as `tone`.
    fn id(&self) -> &'static str;
    fn input(&self) -> Kind;
    fn output(&self) -> Kind;
    /// How many pixels around a pixel the stage reads, for tiling.
    fn halo(&self, params: &Params) -> Result<usize, String>;
    fn run(&self, context: &StageContext, input: Data, params: &Params) -> Result<Data, String>;
}

/// What a stage can read besides the image and its parameters.
pub struct StageContext<'a> {
    pub shot: &'a Shot,
}

/// The parameters of one stage after all layers. Those with a schema are always set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Params(pub(crate) Map<String, Value>);

impl Params {
    pub fn get<T: DeserializeOwned>(&self, name: &str) -> Result<T, String> {
        let value = self.0.get(name).ok_or(format!("{name} is not set"))?;
        T::deserialize(value).map_err(|error| format!("{name}: {error}"))
    }
}

/// The stages that Camphore has, in the order in which they run.
pub struct Registry(pub(crate) Vec<Box<dyn Stage>>);

impl Registry {
    /// The CPU reference of every stage that exists so far.
    pub fn cpu() -> Self {
        Self(vec![
            Box::new(PreProcess),
            Box::new(MeanMerge),
            Box::new(BilinearDemosaic),
            Box::new(WhiteBalance),
            Box::new(GlobalTone),
        ])
    }

    /// Each stage must take what the one before it gives, and no two can have the same name.
    pub fn new(stages: Vec<Box<dyn Stage>>) -> Result<Self, PipelineError> {
        for (i, stage) in stages.iter().enumerate() {
            let (id, input) = (stage.id(), stage.input());
            if stages[..i].iter().any(|it| it.id() == id) {
                return Err(PipelineError::Setup(format!("two stages named {id}")));
            }
            if let Some(before) = i.checked_sub(1).map(|i| &stages[i])
                && before.output() != input
            {
                let (before, output) = (before.id(), before.output());
                let message = format!("{before} gives {output:?}, but {id} takes {input:?}");
                return Err(PipelineError::Setup(message));
            }
        }
        Ok(Self(stages))
    }
}
