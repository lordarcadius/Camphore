use std::io::Cursor;

use image::ImageDecoder;
use image::codecs::jpeg::JpegDecoder;

use super::*;
use crate::tests::REC2020_TO_XYZ;

const SPACES: [OutputSpace; 2] = [OutputSpace::DisplayP3, OutputSpace::Srgb];

/// Red of sRGB in linear Rec.2020.
const SRGB_RED: [f32; 3] = [0.6274039, 0.0690973, 0.0163914];

fn flat(width: usize, height: usize, color: [f32; 3]) -> Data {
    Data {
        kind: Kind::WorkingRgb,
        images: vec![Image {
            width,
            height,
            samples: vec![color; width * height].concat(),
        }],
    }
}

fn pixels(color: [f32; 3], space: OutputSpace) -> Vec<[u8; 3]> {
    let bytes = to_8_bits(&flat(64, 64, color).images[0], space);
    bytes.as_chunks::<3>().0.to_vec()
}

fn mean(pixels: &[[u8; 3]], channel: usize) -> f64 {
    let sum: f64 = pixels.iter().map(|it| f64::from(it[channel])).sum();
    sum / pixels.len() as f64
}

fn assert_mean(color: [f32; 3], space: OutputSpace, expected: [f64; 3]) {
    let pixels = pixels(color, space);
    for (i, expected) in expected.into_iter().enumerate() {
        let mean = mean(&pixels, i);
        assert!((mean - expected).abs() < 0.05, "{color:?} {i}: {mean}");
    }
}

#[test]
fn black_and_white_are_exact() {
    for space in SPACES {
        for (value, expected) in [(0.0, 0), (1.0, 255), (-0.5, 0), (2.0, 255)] {
            let pixels = pixels([value; 3], space);
            assert!(pixels.iter().all(|it| *it == [expected; 3]), "{value}");
        }
    }
}

#[test]
fn gray_stays_gray_and_keeps_its_mean() {
    for space in SPACES {
        assert_mean([0.5; 3], space, [187.516; 3]);
        assert_mean([0.002; 3], space, [6.589; 3]);
        let pixels = pixels([0.5; 3], space);
        assert!(pixels.iter().all(|it| it[0] == it[1] && it[1] == it[2]));
    }
}

#[test]
fn a_color_has_its_known_numbers_in_both_spaces() {
    assert_mean(SRGB_RED, OutputSpace::Srgb, [255.0, 0.0, 0.0]);
    assert_mean(SRGB_RED, OutputSpace::DisplayP3, [233.959, 51.073, 35.333]);
}

#[test]
fn a_color_outside_the_space_keeps_its_luminance() {
    let close = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12);
    assert!(close(fit([1.5, 0.5, 0.25], 0.5), [1.0, 0.5, 0.375]));
    assert!(close(fit([-0.25, 0.5, 0.75], 0.5), [0.0, 0.5, 2.0 / 3.0]));
    assert!(close(
        fit([1.5, -0.5, 0.5], 0.25),
        [2.0 / 3.0, 0.0, 1.0 / 3.0]
    ));
    assert!(close(fit([0.1, 0.9, 0.3], 0.6), [0.1, 0.9, 0.3]));
}

#[test]
fn the_file_has_the_size_the_profile_and_the_colors() {
    for (space, expected) in [
        (OutputSpace::DisplayP3, [234, 51, 35]),
        (OutputSpace::Srgb, [255, 0, 0]),
    ] {
        let file = encode_jpeg(&flat(24, 17, SRGB_RED), space, 95).unwrap();
        let mut decoder = JpegDecoder::new(Cursor::new(file)).unwrap();
        assert_eq!(decoder.dimensions(), (24, 17));
        assert_eq!(
            decoder.icc_profile().unwrap(),
            Some(color_profile(space).unwrap())
        );
        let mut pixels = vec![0; 24 * 17 * 3];
        decoder.read_image(&mut pixels).unwrap();
        for (i, value) in pixels.into_iter().enumerate() {
            assert!(value.abs_diff(expected[i % 3]) <= 3, "{space:?}: {value}");
        }
    }
}

#[test]
fn equal_images_give_equal_files() {
    for space in SPACES {
        let encode = || encode_jpeg(&flat(64, 64, [0.3, 0.2, 0.1]), space, 95).unwrap();
        assert!(encode() == encode(), "{space:?}");
    }
}

/// Through the space of the file or not, Rec.2020 has to come out as the same XYZ.
#[test]
fn the_profile_describes_the_space_of_the_pixels() {
    for (space, to_space) in [
        (OutputSpace::DisplayP3, REC2020_TO_DISPLAY_P3),
        (OutputSpace::Srgb, REC2020_TO_SRGB),
    ] {
        let profile = ColorProfile::new_from_slice(&color_profile(space).unwrap()).unwrap();
        let to_xyz = profile.colorant_matrix().v;
        for row in 0..3 {
            for column in 0..3 {
                let found: f64 = (0..3).map(|i| to_xyz[row][i] * to_space[i][column]).sum();
                let expected = REC2020_TO_XYZ[row][column];
                assert!((found - expected).abs() < 1e-3, "{space:?}: {found}");
            }
        }
    }
}

#[test]
fn the_profile_has_a_fixed_date_the_right_white_and_no_cicp() {
    for space in SPACES {
        let profile = color_profile(space).unwrap();
        assert_eq!(profile[24..36], PROFILE_DATE);
        let d50 = [0, 0, 0xF6, 0xD6, 0, 1, 0, 0, 0, 0, 0xD3, 0x2D];
        assert_eq!(profile[68..80], d50);
        assert!(!profile.windows(4).any(|it| it == b"cicp"));
        let parsed = ColorProfile::new_from_slice(&profile).unwrap();
        let white = parsed.media_white_point.unwrap();
        assert!((white.x - D50.x).abs() < 1e-4 && (white.z - D50.z).abs() < 1e-4);
    }
}

/// The tag `chad` has to turn D65 into D50, and the colors of the space under D65 into those of the profile.
#[test]
fn the_profile_adapts_d65_to_d50() {
    let (x, y) = (0.3127, 0.3290);
    let d65 = [x / y, 1.0, (1.0 - x - y) / y];
    const DISPLAY_P3_TO_XYZ_D65: [[f64; 3]; 3] = [
        [0.4865709, 0.2656677, 0.1982173],
        [0.2289746, 0.6917385, 0.0792869],
        [0.0, 0.0451134, 1.0439444],
    ];
    const SRGB_TO_XYZ_D65: [[f64; 3]; 3] = [
        [0.4123908, 0.3575843, 0.1804808],
        [0.2126390, 0.7151687, 0.0721923],
        [0.0193308, 0.1191948, 0.9505322],
    ];
    for (space, to_xyz_d65) in [
        (OutputSpace::DisplayP3, DISPLAY_P3_TO_XYZ_D65),
        (OutputSpace::Srgb, SRGB_TO_XYZ_D65),
    ] {
        let profile = ColorProfile::new_from_slice(&color_profile(space).unwrap()).unwrap();
        let adapt = profile.chromatic_adaptation.unwrap().v;
        let colorants = profile.colorant_matrix().v;
        for (row, d50) in [D50.x, D50.y, D50.z].into_iter().enumerate() {
            let white: f64 = (0..3).map(|i| adapt[row][i] * d65[i]).sum();
            assert!((white - d50).abs() < 5e-5, "{space:?} {row}: {white}");
            for column in 0..3 {
                let found: f64 = (0..3).map(|i| adapt[row][i] * to_xyz_d65[i][column]).sum();
                let expected = colorants[row][column];
                assert!((found - expected).abs() < 5e-4, "{space:?}: {found}");
            }
        }
    }
}

#[test]
fn every_tag_of_the_profile_starts_at_a_multiple_of_4_bytes() {
    for space in SPACES {
        let profile = color_profile(space).unwrap();
        let number = |at: usize| u32::from_be_bytes(profile[at..at + 4].try_into().unwrap());
        assert_eq!(number(0) as usize, profile.len());
        assert_eq!(profile.len() % 4, 0, "{space:?}");
        for tag in 0..number(128) as usize {
            let offset = number(132 + tag * 12 + 4);
            assert_eq!(offset % 4, 0, "{space:?}: tag {tag} at {offset}");
        }
    }
}

#[test]
fn what_does_not_fit_in_a_jpeg_is_refused() {
    let error = |data: &Data| encode_jpeg(data, OutputSpace::Srgb, 95).unwrap_err();
    let camera = Data {
        kind: Kind::CameraRgb,
        ..flat(2, 2, [0.5; 3])
    };
    assert_eq!(
        error(&camera).to_string(),
        "pipeline input: CameraRgb instead of WorkingRgb"
    );
    let wide = error(&flat(65_536, 1, [0.5; 3])).to_string();
    assert!(wide.starts_with("stage output: "), "{wide}");
}
