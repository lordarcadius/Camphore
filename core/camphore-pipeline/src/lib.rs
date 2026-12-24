//! The image pipeline: interfaces of the stages, their registry and the executor (PRD 8, ADR 0010).
//!
//! Only `preProcess` exists so far. Everything runs on the CPU, on whole images.

mod data;
mod error;
mod pipeline;
mod pre_process;
mod shot;
mod stage;

pub use data::{Data, Image, Kind};
pub use error::PipelineError;
pub use pipeline::{Pipeline, Render, StageReport};
pub use pre_process::PreProcess;
pub use shot::{ColorFilter, Frame, ShadingMap, Shot};
pub use stage::{Params, Registry, Stage, StageContext};

#[cfg(test)]
mod tests;
