//! Reads DNG files for the pipeline (PRD 6.3, CAL-002).
//!
//! It takes what the DNG writer of Android makes: a RAW image with 16 bits and a 2x2 color filter, not compressed.

mod color;
mod error;
mod opcodes;
mod tiff;

use camphore_devicepack::ColorCalibration;
use camphore_pipeline::{ColorFilter, Data, Frame, Image, Kind, Shot};

use color::Light;
pub use error::DngError;
use tiff::{Directory, Tiff, broken};

const NEW_SUBFILE_TYPE: u16 = 254;
const IMAGE_WIDTH: u16 = 256;
const IMAGE_LENGTH: u16 = 257;
const BITS_PER_SAMPLE: u16 = 258;
const COMPRESSION: u16 = 259;
const PHOTOMETRIC_INTERPRETATION: u16 = 262;
const STRIP_OFFSETS: u16 = 273;
const ORIENTATION: u16 = 274;
const SAMPLES_PER_PIXEL: u16 = 277;
const ROWS_PER_STRIP: u16 = 278;
const STRIP_BYTE_COUNTS: u16 = 279;
const SUB_DIRECTORIES: u16 = 330;
const CFA_REPEAT_PATTERN_DIM: u16 = 33421;
const CFA_PATTERN: u16 = 33422;
const EXPOSURE_TIME: u16 = 33434;
const EXIF_DIRECTORY: u16 = 34665;
const ISO_SPEED: u16 = 34855;
const DNG_VERSION: u16 = 50706;
const UNIQUE_CAMERA_MODEL: u16 = 50708;
const LINEARIZATION_TABLE: u16 = 50712;
const BLACK_LEVEL_REPEAT_DIM: u16 = 50713;
const BLACK_LEVEL: u16 = 50714;
const BLACK_LEVEL_DELTA_H: u16 = 50715;
const BLACK_LEVEL_DELTA_V: u16 = 50716;
const WHITE_LEVEL: u16 = 50717;
const COLOR_MATRIX: [u16; 2] = [50721, 50722];
const CAMERA_CALIBRATION: [u16; 2] = [50723, 50724];
const ANALOG_BALANCE: u16 = 50727;
const AS_SHOT_NEUTRAL: u16 = 50728;
const BASELINE_EXPOSURE: u16 = 50730;
const CALIBRATION_ILLUMINANT: [u16; 2] = [50778, 50779];
const ACTIVE_AREA: u16 = 50829;
const FORWARD_MATRIX: [u16; 2] = [50964, 50965];
const OPCODE_LIST_1: u16 = 51008;
const OPCODE_LIST_2: u16 = 51009;
const OPCODE_LIST_3: u16 = 51022;

const COLOR_FILTER_ARRAY: f64 = 32803.0;

/// One RAW photo with what the pipeline has to know about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Dng {
    /// The active area in the numbers of the sensor.
    pub image: Image,
    pub color_filter: ColorFilter,
    pub frame: Frame,
    pub white_balance: [f32; 3],
    pub temperature_k: f64,
    pub calibration: ColorCalibration,
    pub camera: Option<String>,
    /// What the file asks for and the pipeline cannot do yet.
    pub left_out: Vec<String>,
}

impl Dng {
    pub fn read(bytes: &[u8]) -> Result<Self, DngError> {
        let (tiff, main) = Tiff::open(bytes)?;
        if !main.has(DNG_VERSION) {
            return Err(DngError::NotADng(
                "a TIFF file without a DNG version".to_owned(),
            ));
        }
        let raw = raw_directory(&tiff, &main)?;
        let raw = raw.as_ref().unwrap_or(&main);
        let image = read_image(&tiff, raw)?;
        let colors = colors_of_pattern(raw)?;

        let mut left_out = Vec::new();
        let mut opcodes = [Vec::new(), Vec::new(), Vec::new()];
        for (list, tag) in opcodes
            .iter_mut()
            .zip([OPCODE_LIST_1, OPCODE_LIST_2, OPCODE_LIST_3])
        {
            if let Some(bytes) = raw.bytes(tag)? {
                *list = opcodes::parse(bytes)?;
            }
        }
        let [before, linear, after] = opcodes;
        let (shading, others) = opcodes::shading(&linear, colors, image.width, image.height)?;
        left_out.extend(before.iter().chain(&after).map(opcodes::Opcode::name));
        left_out.extend(others);
        match main.number(ORIENTATION)? {
            None | Some(1.0) => {}
            Some(it) => left_out.push(format!("the orientation {it}, so the photo is not upright")),
        }
        match main.number(BASELINE_EXPOSURE)? {
            None | Some(0.0) => {}
            Some(it) => left_out.push(format!("the exposure compensation of {it:+.2} EV")),
        }

        let (black, white) = levels(raw)?;
        let frame = Frame {
            black,
            white,
            shading,
            exposure: exposure(&tiff, &main)?,
        };
        let neutral: [f64; 3] = required(&main, AS_SHOT_NEUTRAL)?;
        if !neutral.iter().all(|it| *it > 0.0) {
            return Err(broken(AS_SHOT_NEUTRAL, "has a color that is not above 0"));
        }
        let lights = lights(&main)?;
        let temperature_k = color::temperature(neutral, &lights)
            .ok_or_else(|| broken(AS_SHOT_NEUTRAL, "fits no color temperature"))?;
        Ok(Self {
            image,
            color_filter: filter(colors)?,
            frame,
            white_balance: neutral.map(|it| it.recip() as f32),
            temperature_k,
            calibration: color::calibration(&lights),
            camera: main.text(UNIQUE_CAMERA_MODEL)?,
            left_out,
        })
    }
}

/// The input of the pipeline from the photos of one burst. The first one gives the white balance and the exposure.
pub fn burst(photos: Vec<Dng>) -> Result<(Shot, Data), DngError> {
    let Some(first) = photos.first() else {
        return Err(DngError::Burst("no photos".to_owned()));
    };
    let size = |it: &Dng| (it.image.width, it.image.height);
    for (i, photo) in photos.iter().enumerate() {
        let different = [
            ("camera", photo.camera != first.camera),
            ("size", size(photo) != size(first)),
            ("color filter", photo.color_filter != first.color_filter),
        ];
        if let Some((what, _)) = different.iter().find(|it| it.1) {
            let message = format!("photo {} has another {what} than the first one", i + 1);
            return Err(DngError::Burst(message));
        }
    }
    let shot = Shot {
        color_filter: first.color_filter,
        defects: Vec::new(),
        frames: photos.iter().map(|it| it.frame.clone()).collect(),
        white_balance: first.white_balance,
        temperature_k: first.temperature_k,
        calibration: first.calibration.clone(),
    };
    let data = Data {
        kind: Kind::SensorBurst,
        images: photos.into_iter().map(|it| it.image).collect(),
    };
    Ok((shot, data))
}

/// The directory with the RAW image, or nothing if that is `main` itself. Many files start with a preview.
fn raw_directory<'a>(
    tiff: &Tiff<'a>,
    main: &Directory<'a>,
) -> Result<Option<Directory<'a>>, DngError> {
    let is_raw = |it: &Directory| -> Result<bool, DngError> {
        let is_full_size = it.number(NEW_SUBFILE_TYPE)?.unwrap_or(0.0) == 0.0;
        Ok(is_full_size && it.number(PHOTOMETRIC_INTERPRETATION)? == Some(COLOR_FILTER_ARRAY))
    };
    if is_raw(main)? {
        return Ok(None);
    }
    for offset in main.numbers(SUB_DIRECTORIES)?.unwrap_or_default() {
        let directory = tiff.directory(offset as usize)?;
        if is_raw(&directory)? {
            return Ok(Some(directory));
        }
    }
    let message = "no image with a color filter pattern";
    Err(DngError::NotSupported(message.to_owned()))
}

/// Joins the strips of the image and cuts out the active area.
fn read_image(tiff: &Tiff, raw: &Directory) -> Result<Image, DngError> {
    for (tag, expected, name) in [
        (COMPRESSION, 1.0, "compression"),
        (BITS_PER_SAMPLE, 16.0, "bits per sample"),
        (SAMPLES_PER_PIXEL, 1.0, "samples per pixel"),
    ] {
        let found = raw.number(tag)?.unwrap_or(1.0);
        if found != expected {
            let message = format!("{name} {found} instead of {expected}");
            return Err(DngError::NotSupported(message));
        }
    }
    for tag in [
        LINEARIZATION_TABLE,
        BLACK_LEVEL_DELTA_H,
        BLACK_LEVEL_DELTA_V,
    ] {
        if raw.has(tag) {
            return Err(DngError::NotSupported(format!("tag {tag}")));
        }
    }
    if !raw.has(STRIP_OFFSETS) {
        return Err(DngError::NotSupported("an image without strips".to_owned()));
    }
    let [width] = required(raw, IMAGE_WIDTH)?.map(|it: f64| it as usize);
    let [height] = required(raw, IMAGE_LENGTH)?.map(|it: f64| it as usize);
    let whole = [0.0, 0.0, height as f64, width as f64];
    let area: [f64; 4] = raw.array(ACTIVE_AREA)?.unwrap_or(whole);
    let [top, left, bottom, right] = area.map(|it| it as usize);
    if top >= bottom || left >= right || bottom > height || right > width {
        return Err(broken(ACTIVE_AREA, "is not inside the image"));
    }

    let rows_per_strip = raw.number(ROWS_PER_STRIP)?.map_or(height, |it| it as usize);
    let offsets = raw.numbers(STRIP_OFFSETS)?.unwrap_or_default();
    let sizes = raw.numbers(STRIP_BYTE_COUNTS)?.unwrap_or_default();
    if rows_per_strip == 0
        || offsets.len() != height.div_ceil(rows_per_strip)
        || sizes.len() != offsets.len()
    {
        return Err(broken(STRIP_OFFSETS, "does not fit the size of the image"));
    }
    let row_size = width * 2;
    let mut samples = Vec::new();
    for (i, (offset, size)) in offsets.into_iter().zip(sizes).enumerate() {
        let first_row = i * rows_per_strip;
        let rows = rows_per_strip.min(height - first_row);
        let strip = tiff.slice(offset as usize, size as usize);
        let strip = strip.filter(|it| it.len() / row_size >= rows);
        let strip = strip.ok_or_else(|| broken(STRIP_OFFSETS, "has a strip that is too short"))?;
        for (y, row) in strip.chunks_exact(row_size).take(rows).enumerate() {
            if (top..bottom).contains(&(first_row + y)) {
                samples.extend(tiff.samples(&row[left * 2..right * 2]).map(f32::from));
            }
        }
    }
    Ok(Image {
        width: right - left,
        height: bottom - top,
        samples,
    })
}

/// The colors of the first 2x2 pixels of the active area: 0 is red, 1 is green, 2 is blue.
fn colors_of_pattern(raw: &Directory) -> Result<[usize; 4], DngError> {
    let size: [f64; 2] = required(raw, CFA_REPEAT_PATTERN_DIM)?;
    if size != [2.0, 2.0] {
        let message = format!("a color filter pattern of {size:?}");
        return Err(DngError::NotSupported(message));
    }
    let colors: [f64; 4] = required(raw, CFA_PATTERN)?;
    Ok(colors.map(|it| it as usize))
}

fn filter(colors: [usize; 4]) -> Result<ColorFilter, DngError> {
    match colors {
        [0, 1, 1, 2] => Ok(ColorFilter::Rggb),
        [1, 0, 2, 1] => Ok(ColorFilter::Grbg),
        [1, 2, 0, 1] => Ok(ColorFilter::Gbrg),
        [2, 1, 1, 0] => Ok(ColorFilter::Bggr),
        _ => {
            let message = format!("the color filter pattern {colors:?}");
            Err(DngError::NotSupported(message))
        }
    }
}

/// The black level of the first 2x2 pixels, and the white level.
fn levels(raw: &Directory) -> Result<([f32; 4], f32), DngError> {
    let size = raw.array(BLACK_LEVEL_REPEAT_DIM)?.unwrap_or([1.0, 1.0]);
    let black = match size {
        [1.0, 1.0] => [raw.number(BLACK_LEVEL)?.unwrap_or(0.0); 4],
        [2.0, 2.0] => required(raw, BLACK_LEVEL)?,
        _ => {
            let message = format!("a black level pattern of {size:?}");
            return Err(DngError::NotSupported(message));
        }
    };
    let white = raw.number(WHITE_LEVEL)?.unwrap_or(65_535.0);
    if black.iter().any(|it| *it >= white) {
        return Err(broken(WHITE_LEVEL, "is not above the black level"));
    }
    Ok((black.map(|it| it as f32), white as f32))
}

/// Exposure time times ISO. Both are in the first directory or in that of EXIF.
fn exposure(tiff: &Tiff, main: &Directory) -> Result<f32, DngError> {
    let exif = main.number(EXIF_DIRECTORY)?;
    let exif = exif.map(|it| tiff.directory(it as usize)).transpose()?;
    let mut product = 1.0;
    for tag in [EXPOSURE_TIME, ISO_SPEED] {
        let mut value = main.number(tag)?;
        if let (None, Some(exif)) = (value, &exif) {
            value = exif.number(tag)?;
        }
        product *= value.ok_or_else(|| missing(tag))?;
    }
    if product > 0.0 {
        Ok(product as f32)
    } else {
        Err(broken(EXPOSURE_TIME, "gives no exposure"))
    }
}

/// The two lights of the calibration, the warmer one first. Files can have them in any order.
fn lights(main: &Directory) -> Result<[Light; 2], DngError> {
    let first = light(main, 0)?;
    if !main.has(CALIBRATION_ILLUMINANT[1]) {
        let mut second = first.clone();
        second.temperature_k += 1.0;
        return Ok([first, second]);
    }
    let mut lights = [first, light(main, 1)?];
    lights.sort_by(|a, b| a.temperature_k.total_cmp(&b.temperature_k));
    if lights[0].temperature_k == lights[1].temperature_k {
        return Err(broken(
            CALIBRATION_ILLUMINANT[1],
            "is the same light as the first",
        ));
    }
    Ok(lights)
}

/// - The forward matrix takes colors after white balance, so factors for single colors in the camera calibration cancel out.
/// - A camera calibration that mixes colors would need another place in the pipeline.
fn light(main: &Directory, i: usize) -> Result<Light, DngError> {
    let matrix = |it: [f64; 9]| {
        [
            [it[0], it[1], it[2]],
            [it[3], it[4], it[5]],
            [it[6], it[7], it[8]],
        ]
    };
    let [number] = required(main, CALIBRATION_ILLUMINANT[i])?;
    let temperature_k = color::light_source(number)
        .ok_or_else(|| DngError::NotSupported(format!("the calibration light {number}")))?;
    let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let balance: [f64; 3] = main.array(ANALOG_BALANCE)?.unwrap_or([1.0; 3]);
    let mut camera = matrix(main.array(CAMERA_CALIBRATION[i])?.unwrap_or(identity));
    let mixes_colors = |row: usize, column: usize| row != column && camera[row][column] != 0.0;
    if (0..9).any(|i| mixes_colors(i / 3, i % 3)) {
        let message = "a camera calibration that mixes colors";
        return Err(DngError::NotSupported(message.to_owned()));
    }
    for (row, factor) in camera.iter_mut().zip(balance) {
        row.iter_mut().for_each(|it| *it *= factor);
    }
    Ok(Light {
        temperature_k,
        to_camera: color::product(&camera, &matrix(required(main, COLOR_MATRIX[i])?)),
        forward: matrix(required(main, FORWARD_MATRIX[i])?),
    })
}

fn required<const N: usize>(directory: &Directory, tag: u16) -> Result<[f64; N], DngError> {
    directory.array(tag)?.ok_or_else(|| missing(tag))
}

fn missing(tag: u16) -> DngError {
    DngError::NotSupported(format!("a file without tag {tag}"))
}
