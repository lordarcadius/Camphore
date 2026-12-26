//! Golden tests: renders of the CPU reference against stored files (PRD 20.1, TEST-002).

mod scene;

use std::fs;
use std::io::{Cursor, ErrorKind};
use std::path::Path;
use std::process::ExitCode;

use camphore_pipeline::{Data, OutputSpace, Pipeline, Registry, encode_jpeg};
use camphore_profile::Mode;
use image::codecs::jpeg::JpegDecoder;
use image::{DynamicImage, ImageDecoder, RgbImage};
use serde_json::{Value, json};

use crate::metrics::{Difference, compare};

pub const FOLDER: &str = "testdata/golden";

/// The highest, so that JPEG hides as little as possible.
const JPEG_QUALITY: u8 = 100;

/// The limits accept samples that are rounded in another way, up to one part in 100,000.
/// They refuse a change of the exposure by 0.0001 EV.
const MIN_PSNR: f64 = 60.0;
const MIN_SSIM: f64 = 0.9998;
const MAX_MEAN_COLOR: f64 = 0.05;
/// Finds single broken pixels, which the other limits miss in a large image. Another rounding reaches 3.5.
const MAX_COLOR: f64 = 5.0;

/// One stored file, `<name>.jpg`.
struct Case {
    name: &'static str,
    space: OutputSpace,
    /// The stages of a profile, above their defaults.
    stages: Value,
}

fn cases() -> [Case; 2] {
    [
        Case {
            name: "invented-neutral",
            space: OutputSpace::DisplayP3,
            stages: json!({}),
        },
        Case {
            name: "invented-toned",
            space: OutputSpace::Srgb,
            stages: json!({
                "preProcess": { "params": { "defectThreshold": 0.5 } },
                "tone": { "params": { "exposureBias": 0.7, "shadowLift": 0.3, "highlightRolloff": 0.5 } },
            }),
        },
    ]
}

pub struct GoldenReport(Vec<CaseReport>);

struct CaseReport {
    name: &'static str,
    /// Missing if there was nothing to compare with.
    difference: Option<Difference>,
    problems: Vec<String>,
}

/// Renders every case and compares it with its file in `folder`.
pub fn check(folder: &Path) -> Result<GoldenReport, String> {
    if !folder.is_dir() {
        return Err(format!("{} is not a folder", folder.display()));
    }
    let report = |case: &Case| {
        let new = render(case)?;
        let path = folder.join(format!("{}.jpg", case.name));
        let (difference, problems) = match fs::read(&path) {
            Ok(stored) => match compare_files(&stored, &new, case.space) {
                Ok((difference, problems)) => (Some(difference), problems),
                Err(problem) => (None, vec![problem]),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {
                (None, vec!["there is no stored file".to_owned()])
            }
            Err(error) => return Err(format!("Cannot read {}: {error}", path.display())),
        };
        Ok(CaseReport {
            name: case.name,
            difference,
            problems,
        })
    };
    cases()
        .iter()
        .map(report)
        .collect::<Result<_, _>>()
        .map(GoldenReport)
}

/// Renders every case and writes it to `folder`.
pub fn update(folder: &Path) -> Result<ExitCode, String> {
    fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot create {}: {error}", folder.display()))?;
    for case in cases() {
        let path = folder.join(format!("{}.jpg", case.name));
        fs::write(&path, render(&case)?)
            .map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
        println!("wrote {}", path.display());
    }
    Ok(ExitCode::SUCCESS)
}

fn render(case: &Case) -> Result<Vec<u8>, String> {
    develop(case).and_then(|it| encode(case, &it))
}

/// The finished image of the pipeline.
fn develop(case: &Case) -> Result<Data, String> {
    let settings: Mode = serde_json::from_value(json!({ "pipeline": case.stages }))
        .map_err(|error| format!("{}: {error}", case.name))?;
    let registry = Registry::cpu();
    let (shot, burst) = scene::burst();
    Pipeline::build(&registry, &settings)
        .and_then(|it| it.run(&shot, burst, &[]))
        .map(|it| it.result)
        .map_err(|error| format!("{}: {error}", case.name))
}

fn encode(case: &Case, image: &Data) -> Result<Vec<u8>, String> {
    encode_jpeg(image, case.space, JPEG_QUALITY).map_err(|error| format!("{}: {error}", case.name))
}

/// The difference between two JPEG files, and what is wrong with it.
fn compare_files(
    stored: &[u8],
    new: &[u8],
    space: OutputSpace,
) -> Result<(Difference, Vec<String>), String> {
    let (stored, stored_profile) =
        decode(stored).map_err(|error| format!("the stored file is broken: {error}"))?;
    let (new, new_profile) =
        decode(new).map_err(|error| format!("the render is broken: {error}"))?;
    if stored.dimensions() != new.dimensions() {
        let ((width, height), (new_width, new_height)) = (stored.dimensions(), new.dimensions());
        return Err(format!(
            "the size is {new_width}x{new_height} instead of {width}x{height}"
        ));
    }
    let difference = compare(&stored, &new, space);
    let mut problems = problems(&difference);
    if stored_profile != new_profile {
        problems.push("the color profile is not the same".to_owned());
    }
    Ok((difference, problems))
}

/// The pixels and the color profile of a JPEG file.
fn decode(file: &[u8]) -> image::ImageResult<(RgbImage, Option<Vec<u8>>)> {
    let mut decoder = JpegDecoder::new(Cursor::new(file))?;
    let profile = decoder.icc_profile()?;
    Ok((DynamicImage::from_decoder(decoder)?.into_rgb8(), profile))
}

fn problems(difference: &Difference) -> Vec<String> {
    let Difference {
        psnr,
        ssim,
        mean_color,
        max_color,
    } = difference;
    let mut problems = Vec::new();
    if *psnr < MIN_PSNR {
        problems.push(format!("PSNR {psnr:.2} dB is below {MIN_PSNR}"));
    }
    if *ssim < MIN_SSIM {
        problems.push(format!("SSIM {ssim:.5} is below {MIN_SSIM}"));
    }
    if *mean_color > MAX_MEAN_COLOR {
        problems.push(format!(
            "the mean color difference {mean_color:.3} is above {MAX_MEAN_COLOR}"
        ));
    }
    if *max_color > MAX_COLOR {
        problems.push(format!(
            "the largest color difference {max_color:.3} is above {MAX_COLOR}"
        ));
    }
    problems
}

impl GoldenReport {
    /// Prints the result and gives the exit code for it.
    pub fn print(&self, as_json: bool) -> ExitCode {
        let is_good = self.0.iter().all(|it| it.problems.is_empty());
        if as_json {
            let cases: Vec<_> = self.0.iter().map(CaseReport::to_json).collect();
            println!("{:#}", json!({ "valid": is_good, "cases": cases }));
        } else {
            self.0.iter().for_each(CaseReport::print);
        }
        ExitCode::from(u8::from(!is_good))
    }
}

impl CaseReport {
    fn print(&self) {
        let name = self.name;
        let state = if self.problems.is_empty() {
            "ok"
        } else {
            "FAILED"
        };
        match self.difference {
            None => println!("{state} {name}"),
            Some(it) if it.psnr == f64::INFINITY => println!("{state} {name}: equal"),
            Some(it) => println!(
                "{state} {name}: PSNR {:.2} dB, SSIM {:.5}, color difference {:.3} mean and {:.3} at most",
                it.psnr, it.ssim, it.mean_color, it.max_color
            ),
        }
        self.problems.iter().for_each(|it| println!("  {it}"));
    }

    /// JSON has no infinity, so `psnr` is null for equal images.
    fn to_json(&self) -> Value {
        let difference = self.difference.map(|it| {
            json!({
                "psnr": it.psnr,
                "ssim": it.ssim,
                "meanColorDifference": it.mean_color,
                "maxColorDifference": it.max_color,
            })
        });
        json!({ "name": self.name, "difference": difference, "problems": self.problems })
    }
}

#[cfg(test)]
mod tests;
