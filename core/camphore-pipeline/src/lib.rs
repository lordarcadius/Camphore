//! The image pipeline: interfaces of the stages, their registry and the executor (PRD 8, ADR 0010).
//!
//! No real stage exists yet. Everything runs on the CPU, on whole images.

mod data;
mod error;
mod pipeline;
mod stage;

pub use data::{Data, Image, Kind};
pub use error::PipelineError;
pub use pipeline::{Pipeline, Render, StageReport};
pub use stage::{Params, Registry, Stage};

#[cfg(test)]
mod tests;
