use image::Rgb;

use super::*;

const SPACES: [OutputSpace; 2] = [OutputSpace::DisplayP3, OutputSpace::Srgb];

/// A soft pattern that is not the same anywhere.
fn pattern() -> RgbImage {
    RgbImage::from_fn(40, 24, |x, y| {
        Rgb([40 + x * 3, 60 + y * 5, 50 + (x * y) % 90].map(|it| it as u8))
    })
}

#[test]
fn equal_images_have_no_difference() {
    for space in SPACES {
        let difference = compare(&pattern(), &pattern(), space);
        assert_eq!(difference.psnr, f64::INFINITY);
        assert!((difference.ssim - 1.0).abs() < 1e-12);
        assert_eq!((difference.mean_color, difference.max_color), (0.0, 0.0));
    }
}

/// One step of 255 everywhere is 48.13 dB, and one step in a quarter of the values is 6.02 dB better.
#[test]
fn psnr_has_its_known_numbers() {
    let image = pattern();
    let mut brighter = image.clone();
    brighter.iter_mut().for_each(|it| *it += 1);
    assert!((psnr(&image, &brighter) - 48.1308).abs() < 1e-4);
    let mut quarter = image.clone();
    quarter.iter_mut().step_by(4).for_each(|it| *it += 1);
    assert!((psnr(&image, &quarter) - 54.1514).abs() < 1e-4);
}

/// Without structure, only the part of the formula with the means is left: (2ab + C1) / (a² + b² + C1).
#[test]
fn ssim_has_its_known_numbers() {
    let flat = |value| RgbImage::from_pixel(16, 16, Rgb([value; 3]));
    let expected = (2.0 * 100.0 * 120.0 + 6.5025) / (100.0 * 100.0 + 120.0 * 120.0 + 6.5025);
    assert!((ssim(&flat(100), &flat(120)) - expected).abs() < 1e-9);
    let mut negative = pattern();
    negative.iter_mut().for_each(|it| *it = 255 - *it);
    assert!(ssim(&pattern(), &negative) < 0.0);
}

#[test]
fn white_and_red_have_their_known_place_in_lab() {
    let close = |found: [f64; 3], expected: [f64; 3]| {
        let far = found
            .iter()
            .zip(expected)
            .any(|(a, b)| (a - b).abs() > 0.05);
        assert!(!far, "{found:?} instead of {expected:?}");
    };
    for space in SPACES {
        close(lab([255; 3], space), [100.0, 0.0, 0.0]);
        close(lab([0; 3], space), [0.0; 3]);
    }
    close(lab([255, 0, 0], OutputSpace::Srgb), [54.29, 80.81, 69.89]);
}

/// Pairs from the test data of Sharma et al., chosen where wrong programs often fail.
#[test]
fn ciede2000_has_its_published_numbers() {
    for (first, second, expected) in [
        ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
        ([50.0, -1.3802, -84.2814], [50.0, 0.0, -82.7485], 1.0),
        ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
        ([50.0, 2.49, -0.001], [50.0, -2.49, 0.0009], 7.1792),
        ([50.0, 2.49, -0.001], [50.0, -2.49, 0.0011], 7.2195),
        ([50.0, 2.5, 0.0], [50.0, 0.0, -2.5], 4.3065),
        ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
        ([50.0, 2.5, 0.0], [56.0, -27.0, -3.0], 31.9030),
        (
            [60.2574, -34.0099, 36.2677],
            [60.4626, -34.1751, 39.4387],
            1.2644,
        ),
        (
            [22.7233, 20.0904, -46.6940],
            [23.0331, 14.9730, -42.5619],
            2.0373,
        ),
        (
            [2.0776, 0.0795, -1.1350],
            [0.9033, -0.0636, -0.5514],
            0.9082,
        ),
    ] {
        for found in [ciede2000(first, second), ciede2000(second, first)] {
            assert!(
                (found - expected).abs() < 1e-4,
                "{first:?} {second:?}: {found}"
            );
        }
    }
}
