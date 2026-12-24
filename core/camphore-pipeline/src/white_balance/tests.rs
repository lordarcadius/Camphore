use camphore_devicepack::{ColorCalibration, Illuminant};

use crate::tests::{REC2020_TO_XYZ, shot};
use crate::*;

const CLOSE: f32 = 1e-6;

/// A camera that sees the colors of Rec.2020 under a light of 2500 K. Under 5000 K, red and blue are swapped.
fn swapping() -> ColorCalibration {
    let light = |temperature_k, forward_matrix| Illuminant {
        temperature_k,
        forward_matrix,
    };
    let swapped = REC2020_TO_XYZ.map(|[r, g, b]| [b, g, r]);
    ColorCalibration {
        illuminants: [light(2500.0, REC2020_TO_XYZ), light(5000.0, swapped)],
    }
}

fn try_run(shot: &Shot, pixel: [f32; 3]) -> Result<[f32; 3], String> {
    let input = Data {
        kind: Kind::CameraRgb,
        images: vec![Image {
            width: 1,
            height: 1,
            samples: pixel.into(),
        }],
    };
    let output = WhiteBalance.run(&StageContext { shot }, input, &Params::default())?;
    assert_eq!(output.kind, Kind::WorkingRgb);
    Ok(output.images[0].samples[..].try_into().unwrap())
}

fn assert_color(shot: &Shot, pixel: [f32; 3], expected: [f32; 3]) {
    let result = try_run(shot, pixel).unwrap();
    let is_close = |(a, b): (&f32, &f32)| (a - b).abs() <= CLOSE;
    assert!(
        result.iter().zip(&expected).all(is_close),
        "{pixel:?}: {result:?} instead of {expected:?}"
    );
}

/// The numbers of BT.2020. Its white is D65, the matrix has D50, and Bradford leads from one to the other.
#[test]
fn the_working_space_has_the_primaries_of_rec2020() {
    const D50_TO_D65: [[f64; 3]; 3] = [
        [0.9555126, -0.0230730, 0.0633091],
        [-0.0283248, 1.0099429, 0.0210544],
        [0.0123287, -0.0205353, 1.3307137],
    ];
    let chromaticity = |rgb: [f64; 3]| {
        let times = |matrix: [[f64; 3]; 3], v: [f64; 3]| {
            matrix.map(|row| row.iter().zip(v).map(|(a, b)| a * b).sum::<f64>())
        };
        let xyz = times(D50_TO_D65, times(REC2020_TO_XYZ, rgb));
        let sum: f64 = xyz.iter().sum();
        [xyz[0] / sum, xyz[1] / sum]
    };
    for (rgb, expected) in [
        ([1.0, 0.0, 0.0], [0.708, 0.292]),
        ([0.0, 1.0, 0.0], [0.170, 0.797]),
        ([0.0, 0.0, 1.0], [0.131, 0.046]),
        ([1.0, 1.0, 1.0], [0.3127, 0.3290]),
    ] {
        let found = chromaticity(rgb);
        for i in 0..2 {
            assert!((found[i] - expected[i]).abs() < 1e-6, "{rgb:?}: {found:?}");
        }
    }
}

#[test]
fn a_camera_with_the_colors_of_the_working_space_changes_nothing() {
    let shot = shot(vec![]);
    for pixel in [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.25, 0.5, 0.75],
        [-0.25, 0.5, -0.125],
    ] {
        assert_color(&shot, pixel, pixel);
    }
}

#[test]
fn the_color_temperature_mixes_the_two_matrices() {
    let red = |temperature_k, expected| {
        let shot = Shot {
            temperature_k,
            calibration: swapping(),
            ..shot(vec![])
        };
        assert_color(&shot, [1.0, 0.0, 0.0], expected);
    };
    red(2000.0, [1.0, 0.0, 0.0]);
    red(2500.0, [1.0, 0.0, 0.0]);
    red(1e6 / 350.0, [0.75, 0.0, 0.25]);
    red(1e6 / 300.0, [0.5, 0.0, 0.5]);
    red(5000.0, [0.0, 0.0, 1.0]);
    red(9000.0, [0.0, 0.0, 1.0]);
}

#[test]
fn only_the_ratio_of_the_gains_counts() {
    for white_balance in [[2.0, 1.0, 1.5], [1.0, 0.5, 0.75]] {
        let shot = Shot {
            white_balance,
            ..shot(vec![])
        };
        assert_color(&shot, [0.25, 0.5, 0.125], [0.5, 0.5, 0.1875]);
        assert_color(&shot, [-0.25, 0.0, 0.0], [-0.5, 0.0, 0.0]);
    }
}

#[test]
fn clipped_pixels_become_white() {
    for white_balance in [[2.0, 1.0, 1.5], [0.8, 1.0, 2.5]] {
        let shot = Shot {
            white_balance,
            ..shot(vec![])
        };
        assert_color(&shot, [1.0; 3], [1.0; 3]);
        assert_color(&shot, [1.8; 3], [1.0; 3]);
    }
}

#[test]
fn gray_stays_gray_if_the_rows_of_a_matrix_are_a_little_off() {
    let mut shot = shot(vec![]);
    for light in &mut shot.calibration.illuminants {
        light.forward_matrix[0][0] += 0.02;
        light.forward_matrix[2][2] -= 0.02;
    }
    assert_color(&shot, [0.5; 3], [0.5; 3]);
}

#[test]
fn data_without_a_usable_result_is_refused() {
    let error = |change: fn(&mut Shot)| {
        let mut shot = shot(vec![]);
        shot.calibration = swapping();
        change(&mut shot);
        try_run(&shot, [0.5; 3]).unwrap_err()
    };
    assert_eq!(
        error(|it| it.white_balance[1] = 0.0),
        "white balance [1.0, 0.0, 1.0]"
    );
    assert_eq!(
        error(|it| it.white_balance[2] = f32::NAN),
        "white balance [1.0, 1.0, NaN]"
    );
    assert_eq!(
        error(|it| it.temperature_k = 0.0),
        "color temperatures [2500.0, 5000.0, 0.0]"
    );
    assert_eq!(
        error(|it| it.calibration.illuminants.reverse()),
        "color temperatures [5000.0, 2500.0, 5000.0]"
    );
    assert_eq!(
        error(|it| it.calibration.illuminants[1].temperature_k = 2500.0),
        "color temperatures [2500.0, 2500.0, 5000.0]"
    );
    for value in [f64::NAN, f64::INFINITY, -9.0] {
        let mut shot = shot(vec![]);
        shot.calibration.illuminants[1].forward_matrix[0][0] = value;
        assert_eq!(
            try_run(&shot, [0.5; 3]).unwrap_err(),
            "color matrix without a usable white"
        );
    }
}
