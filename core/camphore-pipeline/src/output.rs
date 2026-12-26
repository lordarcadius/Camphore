use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use moxcms::{ColorProfile, ProfileText, Xyzd, adaption_matrix_d};

use crate::{Data, Image, Kind, PipelineError};

/// The color space of a finished image (PRD 9.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputSpace {
    DisplayP3,
    Srgb,
}

const REC2020_LUMINANCE: [f64; 3] = [0.2627002, 0.6779981, 0.0593017];

const REC2020_TO_DISPLAY_P3: [[f64; 3]; 3] = [
    [1.3435783, -0.2821797, -0.0613986],
    [-0.0652975, 1.0757879, -0.0104905],
    [0.0028218, -0.0195985, 1.0167767],
];

const REC2020_TO_SRGB: [[f64; 3]; 3] = [
    [1.6604910, -0.5876411, -0.0728499],
    [-0.1245505, 1.1328999, -0.0083494],
    [-0.0181508, -0.1005789, 1.1187297],
];

/// The white point of Display P3 and sRGB. The constant of moxcms comes from a color temperature and is less exact.
const D65: Xyzd = Xyzd {
    x: 0.95046,
    y: 1.0,
    z: 1.08906,
};

/// The white point of every ICC profile.
const D50: Xyzd = Xyzd {
    x: 0.9642,
    y: 1.0,
    z: 0.8249,
};

/// January 1, 2000 in the format of the ICC header. The real time would make equal images differ.
const PROFILE_DATE: [u8; 12] = [0x07, 0xD0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0];

/// Writes the finished image of the pipeline as JPEG with its color profile. `quality` goes from 1 to 100.
pub fn encode_jpeg(data: &Data, space: OutputSpace, quality: u8) -> Result<Vec<u8>, PipelineError> {
    data.check(Kind::WorkingRgb).map_err(PipelineError::Input)?;
    let image = &data.images[0];
    let failed = |message| PipelineError::Stage {
        stage: "output",
        message,
    };
    let mut file = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut file, quality);
    encoder
        .set_icc_profile(color_profile(space).map_err(failed)?)
        .map_err(|error| failed(error.to_string()))?;
    let (width, height) = (image.width as u32, image.height as u32);
    encoder
        .write_image(
            &to_8_bits(image, space),
            width,
            height,
            ExtendedColorType::Rgb8,
        )
        .map_err(|error| failed(error.to_string()))?;
    Ok(file)
}

/// Red, green and blue of each pixel with the curve of sRGB, which Display P3 has too.
fn to_8_bits(image: &Image, space: OutputSpace) -> Vec<u8> {
    let matrix = match space {
        OutputSpace::DisplayP3 => REC2020_TO_DISPLAY_P3,
        OutputSpace::Srgb => REC2020_TO_SRGB,
    };
    let mut bytes = Vec::with_capacity(image.samples.len());
    for (i, pixel) in image.samples.as_chunks::<3>().0.iter().enumerate() {
        let pixel = pixel.map(f64::from);
        let times = |row: [f64; 3]| row[0] * pixel[0] + row[1] * pixel[1] + row[2] * pixel[2];
        let color = fit(matrix.map(times), times(REC2020_LUMINANCE));
        let dither = dither(i % image.width, i / image.width);
        bytes.extend(color.map(|it| (srgb_curve(it) * 255.0 + dither) as u8));
    }
    bytes
}

/// Moves a color toward the gray of the same luminance until red, green and blue are from 0 to 1.
/// To clip each of them would change the hue, and make noise in the shadows brighter.
fn fit(color: [f64; 3], luminance: f64) -> [f64; 3] {
    if luminance <= 0.0 || luminance >= 1.0 {
        return [luminance.clamp(0.0, 1.0); 3];
    }
    let part = |it: f64| match it {
        _ if it > 1.0 => (1.0 - luminance) / (it - luminance),
        _ if it < 0.0 => luminance / (luminance - it),
        _ => 1.0,
    };
    let part = color.map(part).into_iter().fold(1.0, f64::min);
    color.map(|it| (luminance + (it - luminance) * part).clamp(0.0, 1.0))
}

fn srgb_curve(linear: f64) -> f64 {
    if linear <= 0.0031308 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

/// Between 0 and 1 without reaching them, without a visible pattern, and always the same for one place in the image.
/// Added before the decimals are cut off, it turns the steps of smooth areas into fine grain.
fn dither(x: usize, y: usize) -> f64 {
    let mut hash = (x as u32).wrapping_add((y as u32) << 16);
    for (shift, factor) in [(16, 0x21F0_AAAD), (15, 0xD35A_2D97)] {
        hash = (hash ^ (hash >> shift)).wrapping_mul(factor);
    }
    (f64::from(hash ^ (hash >> 15)) + 0.5) / 4_294_967_296.0
}

/// The ICC profile of the space.
/// - Without the tag `cicp`: moxcms gives Display P3 the code of the cinema variant, which has another white.
/// - With D50 as white point and a fixed date, neither of which moxcms does by itself.
/// - With the matrix from D65 to D50 in the tag `chad`. moxcms writes the cone matrix that it is made from.
/// - With texts of an even length: ICC wants each tag to start at a multiple of 4 bytes, and moxcms does not pad them.
fn color_profile(space: OutputSpace) -> Result<Vec<u8>, String> {
    let (mut profile, name) = match space {
        OutputSpace::DisplayP3 => (ColorProfile::new_display_p3(), "Display P3"),
        OutputSpace::Srgb => (ColorProfile::new_srgb(), "sRGB"),
    };
    profile.description = Some(ProfileText::PlainString(name.to_string()));
    profile.copyright = Some(ProfileText::PlainString("No copyright".to_string()));
    profile.cicp = None;
    profile.white_point = D50;
    profile.media_white_point = Some(D50);
    profile.chromatic_adaptation = Some(adaption_matrix_d(D65.to_xyz(), D50.to_xyz()));
    let mut bytes = profile.encode().map_err(|error| error.to_string())?;
    bytes[24..36].copy_from_slice(&PROFILE_DATE);
    Ok(bytes)
}

#[cfg(test)]
mod tests;
