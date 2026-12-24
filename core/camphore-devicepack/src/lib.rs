//! Device packs: the data that describes one phone, its JSON Schemas and its loader (PRD 16).
//!
//! Only the files that Phase 1 needs have a format. The loader lists the others as not checked.

mod error;
mod matching;
mod model;

use std::collections::BTreeMap;

use camphore_profile::Profile;
use camphore_profile::format::{Document, FormatVersion, is_slug};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub use error::{DevicePackError, Note};
pub use matching::{Match, Packs, Phone};
pub use model::{
    Capabilities, ColorCalibration, Device, DeviceMatch, Illuminant, Lens, LensCapabilities,
    Requires, Status,
};
use model::{GENERIC, PackFile};

/// The files of a pack by their path, with `/` between folders. In the app they come from the APK.
pub type Files = BTreeMap<String, Vec<u8>>;

const DEVICE: &str = "device.json";
const CAPABILITIES: &str = "capabilities.json";
const MAIN_LENS: &str = "main";

#[derive(Debug, Clone, PartialEq)]
pub struct DevicePack {
    pub device: Device,
    pub capabilities: Capabilities,
    pub lenses: BTreeMap<String, Lens>,
    pub color: BTreeMap<String, ColorCalibration>,
    pub profiles: BTreeMap<String, Profile>,
}

#[derive(Debug)]
pub struct Loaded {
    pub pack: DevicePack,
    pub warnings: Vec<Note>,
    /// Files that belong in a pack but have no format yet, and parameters in its profiles that have no schema yet.
    pub not_checked: Vec<String>,
}

impl DevicePack {
    /// Reads and checks a pack. `folder` is the name of its folder.
    /// - `device.json` gives the version for the whole pack. A newer minor version turns unknown keys and files into warnings.
    /// - Each file is checked on its own, then the links between files.
    /// - The pack `generic` has only `device.json` and profiles. Its capabilities are all "not tested".
    /// - Every problem is reported. Nothing is clamped, because a pack holds measurements.
    pub fn load(folder: &str, files: &Files) -> Result<Loaded, DevicePackError> {
        let is_newer = is_newer_minor(files)?;
        let mut reader = Reader::new(files, is_newer);
        if is_newer {
            reader.unknown(DEVICE, "made for a newer version".to_owned());
        }
        let device: Option<Device> = reader.read(DEVICE);
        let is_generic = folder == GENERIC;
        let capabilities: Option<Capabilities> = if is_generic {
            Some(Capabilities::default())
        } else {
            reader.read(CAPABILITIES)
        };
        let mut lenses = BTreeMap::new();
        let mut color = BTreeMap::new();
        let mut profiles = BTreeMap::new();

        for path in files.keys() {
            if is_generic && !is_generic_file(path) {
                reader.unknown(path, "the generic pack has no such file".to_owned());
                continue;
            }
            match PathKind::of(path) {
                PathKind::Known => {}
                PathKind::Lens(lens) => {
                    lenses.extend(reader.read(path).map(|it| (lens.to_owned(), it)));
                }
                PathKind::Color(lens) => {
                    reader.require_lens(path, lens);
                    color.extend(reader.read(path).map(|it| (lens.to_owned(), it)));
                }
                PathKind::Profile(name) => {
                    profiles.extend(reader.read_profile(path).map(|it| (name.to_owned(), it)));
                }
                PathKind::NoFormatYet { lens } => {
                    if let Some(lens) = lens {
                        reader.require_lens(path, lens);
                    }
                    reader.not_checked.push(path.clone());
                }
                PathKind::Unknown => reader.unknown(path, "a pack has no such file".to_owned()),
            }
        }

        if let Some(device) = device.as_ref().filter(|it| it.id != folder) {
            let message = format!("id is {:?}, but the folder is {folder:?}", device.id);
            reader.problem(DEVICE, message);
        }
        for lens in capabilities
            .iter()
            .flat_map(|it| &it.lenses)
            .flat_map(BTreeMap::keys)
        {
            reader.require_lens(CAPABILITIES, lens);
        }
        if !is_generic {
            reader.require_lens(DEVICE, MAIN_LENS);
        }
        if lenses
            .get(MAIN_LENS)
            .is_some_and(|it: &Lens| it.zoom_ratio != 1.0)
        {
            reader.problem(
                &lens_path(MAIN_LENS),
                "zoomRatio of the main lens must be 1".to_owned(),
            );
        }

        match (device, capabilities) {
            (Some(device), Some(capabilities)) if reader.problems.is_empty() => Ok(Loaded {
                pack: Self {
                    device,
                    capabilities,
                    lenses,
                    color,
                    profiles,
                },
                warnings: reader.warnings,
                not_checked: reader.not_checked,
            }),
            _ => Err(DevicePackError::Invalid(reader.problems)),
        }
    }

    pub fn lens(&self, id: &str) -> Option<&Lens> {
        self.lenses.get(id)
    }
}

/// The JSON Schemas of the pack files, by their file name in `schemas/device-pack/`.
pub fn json_schemas() -> [(&'static str, Value); 4] {
    [
        (
            "device.schema.json",
            schemars::schema_for!(Device).to_value(),
        ),
        (
            "capabilities.schema.json",
            schemars::schema_for!(Capabilities).to_value(),
        ),
        ("lens.schema.json", schemars::schema_for!(Lens).to_value()),
        (
            "color.schema.json",
            schemars::schema_for!(ColorCalibration).to_value(),
        ),
    ]
}

/// A missing or broken version is not handled here. Reading `device.json` reports it.
fn is_newer_minor(files: &Files) -> Result<bool, DevicePackError> {
    let file = files.get(DEVICE).and_then(|it| Document::parse(it).ok());
    let Some(schema) = file.as_ref().and_then(Document::schema) else {
        return Ok(false);
    };
    match FormatVersion::of(schema, "camphore.device-pack") {
        FormatVersion::Current => Ok(false),
        FormatVersion::NewerMinor => Ok(true),
        FormatVersion::NewerMajor => Err(DevicePackError::TooNew(schema.to_owned())),
        FormatVersion::OtherFormat => Err(DevicePackError::NotAPack(schema.to_owned())),
    }
}

fn is_generic_file(path: &str) -> bool {
    path == DEVICE || path == "README.md" || path.starts_with("profiles/")
}

fn lens_path(lens: &str) -> String {
    format!("lenses/{lens}.json")
}

struct Reader<'a> {
    files: &'a Files,
    is_newer: bool,
    problems: Vec<Note>,
    warnings: Vec<Note>,
    not_checked: Vec<String>,
}

impl<'a> Reader<'a> {
    fn new(files: &'a Files, is_newer: bool) -> Self {
        Self {
            files,
            is_newer,
            problems: Vec::new(),
            warnings: Vec::new(),
            not_checked: Vec::new(),
        }
    }

    fn problem(&mut self, file: &str, message: String) {
        self.problems.push(Note {
            file: file.to_owned(),
            message,
        });
    }

    fn unknown(&mut self, file: &str, message: String) {
        let notes = if self.is_newer {
            &mut self.warnings
        } else {
            &mut self.problems
        };
        notes.push(Note {
            file: file.to_owned(),
            message,
        });
    }

    fn require_lens(&mut self, file: &str, lens: &str) {
        let path = lens_path(lens);
        if !self.files.contains_key(&path) {
            self.problem(file, format!("needs {path}, which is missing"));
        }
    }

    fn read<T: PackFile + Serialize + DeserializeOwned>(&mut self, path: &str) -> Option<T> {
        let Some(bytes) = self.files.get(path) else {
            self.problem(path, "missing".to_owned());
            return None;
        };
        match Document::parse(bytes).and_then(|it| it.read::<T>()) {
            Ok((content, unknown_keys)) => {
                for key in unknown_keys {
                    self.unknown(path, format!("unknown key {key}"));
                }
                for rule in content.broken_rules() {
                    self.problem(path, rule);
                }
                Some(content)
            }
            Err(message) => {
                self.problem(path, message);
                None
            }
        }
    }

    fn read_profile(&mut self, path: &str) -> Option<Profile> {
        match Profile::from_json(self.files.get(path)?) {
            Ok(loaded) => {
                let warnings = loaded.warnings.iter().map(ToString::to_string);
                let file = path.to_owned();
                self.warnings.extend(warnings.map(|message| Note {
                    file: file.clone(),
                    message,
                }));
                let paths = loaded.not_checked.iter();
                self.not_checked
                    .extend(paths.map(|it| format!("{path}: {it}")));
                Some(loaded.profile)
            }
            Err(error) => {
                self.problem(path, error.to_string());
                None
            }
        }
    }
}

/// What a path in a pack stands for (PRD 16.1).
enum PathKind<'a> {
    /// Read by name, or a text for people.
    Known,
    Lens(&'a str),
    Color(&'a str),
    Profile(&'a str),
    NoFormatYet {
        lens: Option<&'a str>,
    },
    Unknown,
}

impl<'a> PathKind<'a> {
    fn of(path: &'a str) -> Self {
        let slug = |file: &'a str, ending: &str| file.strip_suffix(ending).filter(|it| is_slug(it));
        let parts: Vec<&str> = path.split('/').collect();
        let kind = match parts[..] {
            [DEVICE | CAPABILITIES | "README.md"] => Some(Self::Known),
            ["lenses", file] => slug(file, ".json").map(Self::Lens),
            ["calibration", "color", file] => slug(file, ".json").map(Self::Color),
            [
                "calibration",
                "noise" | "shading" | "geometry" | "blur" | "defects",
                file,
            ] => slug(file, ".json").map(|lens| Self::NoFormatYet { lens: Some(lens) }),
            ["profiles", folder, "profile.json"] => slug(folder, ".camprofile").map(Self::Profile),
            ["profiles", folder, "README.md"] | ["profiles", folder, "luts" | "previews", _] => {
                slug(folder, ".camprofile").map(|_| Self::NoFormatYet { lens: None })
            }
            [
                "policy",
                "lens-selection.json" | "budgets.json" | "portrait.json",
            ]
            | ["quirks.json"]
            | ["tests", "expectations.json"] => Some(Self::NoFormatYet { lens: None }),
            _ => None,
        };
        kind.unwrap_or(Self::Unknown)
    }
}

#[cfg(test)]
mod tests;
