//! The image pipeline: interfaces of the stages, their registry and the executor (PRD 8, ADR 0010).
//!
//! `preProcess`, `merge`, `demosaic`, `whiteBalance` and `tone` exist so far, and `encode_jpeg` writes the result. Everything runs on the CPU, on whole images.

mod data;
mod demosaic;
mod error;
mod merge;
mod output;
mod pipeline;
mod pre_process;
mod shot;
mod stage;
mod tone;
mod white_balance;

pub use data::{Data, Image, Kind};
pub use demosaic::BilinearDemosaic;
pub use error::PipelineError;
pub use merge::MeanMerge;
pub use output::{OutputSpace, encode_jpeg};
pub use pipeline::{Pipeline, Render, StageReport};
pub use pre_process::PreProcess;
pub use shot::{ColorFilter, Frame, ShadingMap, Shot};
pub use stage::{Params, Registry, Stage, StageContext};
pub use tone::GlobalTone;
pub use white_balance::WhiteBalance;

#[cfg(test)]
mod tests;
