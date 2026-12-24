use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::DevicePack;
use crate::model::{Device, DeviceMatch, GENERIC};

/// The phone that Camphore runs on, as far as it matters for finding its device pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phone {
    manufacturer: String,
    model: String,
    device: String,
    product: String,
    camera_fingerprint: Option<String>,
}

/// The device pack for a phone (ADR 0009).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Match<'a> {
    /// The phone and its cameras are the ones the pack was made for.
    Confirmed(&'a DevicePack),
    /// The cameras are not known to be the same. Use only the profiles of the pack, and tell the user.
    Unconfirmed(&'a DevicePack),
    /// No pack is for this phone. This is the generic one.
    Generic(&'a DevicePack),
}

/// Every device pack that Camphore can choose from.
#[derive(Debug)]
pub struct Packs {
    generic: DevicePack,
    others: Vec<DevicePack>,
}

impl Packs {
    /// Needs exactly one generic pack. No two packs may fit the same phone equally well.
    pub fn new(packs: Vec<DevicePack>) -> Result<Self, String> {
        let (mut generic, others): (Vec<_>, Vec<_>) =
            packs.into_iter().partition(|it| it.device.id == GENERIC);
        let generic = match (generic.pop(), generic.is_empty()) {
            (Some(pack), true) => pack,
            _ => return Err("there must be exactly one generic pack".to_owned()),
        };
        for (i, first) in others.iter().enumerate() {
            for second in &others[i + 1..] {
                if first.device.can_tie(&second.device) {
                    let (first, second) = (&first.device.id, &second.device.id);
                    return Err(format!("{first} and {second} can match the same phone"));
                }
            }
        }
        Ok(Self { generic, others })
    }

    /// Finds the pack whose `match` names the most values of this phone, then compares the cameras.
    pub fn find(&self, phone: &Phone) -> Match<'_> {
        let fitting = self
            .others
            .iter()
            .filter_map(|pack| Some((pack.device.fit(phone)?, pack)));
        let Some((_, pack)) = fitting.max_by_key(|(fit, _)| *fit) else {
            return Match::Generic(&self.generic);
        };
        let known = &pack.device.camera_fingerprints;
        match &phone.camera_fingerprint {
            Some(it) if known.iter().flatten().any(|known| known == it) => Match::Confirmed(pack),
            _ => Match::Unconfirmed(pack),
        }
    }
}

impl Device {
    /// How many values the best entry of `match` names. `None` if no entry is for this phone.
    fn fit(&self, phone: &Phone) -> Option<usize> {
        let entries = self.matches.iter().flatten();
        entries
            .filter(|it| it.is_for(phone))
            .map(DeviceMatch::named_values)
            .max()
    }

    fn can_tie(&self, other: &Self) -> bool {
        let mut entries = self.matches.iter().flatten();
        entries.any(|a| other.matches.iter().flatten().any(|b| a.can_tie(b)))
    }
}

impl DeviceMatch {
    fn is_for(&self, phone: &Phone) -> bool {
        self.manufacturer == phone.manufacturer
            && self.model == phone.model
            && self.device.as_ref().is_none_or(|it| *it == phone.device)
            && self.product.as_ref().is_none_or(|it| *it == phone.product)
    }

    fn named_values(&self) -> usize {
        2 + usize::from(self.device.is_some()) + usize::from(self.product.is_some())
    }

    /// True if a phone can exist that both entries fit equally well.
    fn can_tie(&self, other: &Self) -> bool {
        let can_agree =
            |a: &Option<String>, b: &Option<String>| a.is_none() || b.is_none() || a == b;
        self.manufacturer == other.manufacturer
            && self.model == other.model
            && can_agree(&self.device, &other.device)
            && can_agree(&self.product, &other.product)
            && self.named_values() == other.named_values()
    }
}

impl Phone {
    /// Reads the capability report that the camera layer writes (`CapabilityReport.kt`).
    pub fn from_report(json: &[u8]) -> Result<Self, String> {
        let report: Report = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        if report.schema != "camphore.capability-report/1" {
            return Err(format!("not a capability report: {:?}", report.schema));
        }
        let camera_fingerprint = camera_fingerprint(report.cameras);
        let DeviceStrings {
            manufacturer,
            model,
            device,
            product,
        } = report.device;
        Ok(Self {
            manufacturer,
            model,
            device,
            product,
            camera_fingerprint,
        })
    }

    /// The value for `cameraFingerprints` in `device.json`. `None` if a camera could not be read.
    pub fn camera_fingerprint(&self) -> Option<&str> {
        self.camera_fingerprint.as_deref()
    }
}

/// The hash that ADR 0009 defines. A change to it makes the fingerprints of all packs useless.
fn camera_fingerprint(cameras: Vec<Camera>) -> Option<String> {
    let mut lines = Vec::new();
    for Camera { id, details } in cameras {
        let mut details = details?;
        if details.facing.as_deref() == Some("EXTERNAL") {
            continue;
        }
        details.physical_ids.sort();
        let Arrays {
            pixel_array,
            active_array,
        } = details.sensor.arrays;
        let pixels = pixel_array.map(|it| format!("{}x{}", it.width, it.height));
        let active =
            active_array.map(|it| format!("{},{},{},{}", it.left, it.top, it.right, it.bottom));
        let line = [
            details.physical_ids.join(","),
            pixels.unwrap_or_default(),
            active.unwrap_or_default(),
        ];
        lines.push((id, line.join("|")));
    }
    lines.sort();
    let mut hash = Sha256::new();
    for (id, line) in lines {
        hash.update(format!("{id}|{line}\n"));
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Some(format!("sha256:{hex}"))
}

#[derive(Deserialize)]
struct Report {
    schema: String,
    device: DeviceStrings,
    cameras: Vec<Camera>,
}

#[derive(Deserialize)]
struct DeviceStrings {
    manufacturer: String,
    model: String,
    device: String,
    product: String,
}

#[derive(Deserialize)]
struct Camera {
    id: String,
    details: Option<Details>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    physical_ids: Vec<String>,
    facing: Option<String>,
    sensor: Sensor,
}

#[derive(Deserialize)]
struct Sensor {
    arrays: Arrays,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Arrays {
    pixel_array: Option<Size>,
    active_array: Option<Area>,
}

#[derive(Deserialize)]
struct Size {
    width: i32,
    height: i32,
}

#[derive(Deserialize)]
struct Area {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[cfg(test)]
mod tests;
