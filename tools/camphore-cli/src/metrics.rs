use camphore_pipeline::OutputSpace;
use image::RgbImage;

/// Edge of the squares that SSIM looks at, and the distance from one to the next.
const WINDOW: u32 = 8;
const WINDOW_STEP: u32 = 4;

const D50: [f64; 3] = [0.9642, 1.0, 0.8249];

const DISPLAY_P3_TO_XYZ_D50: [[f64; 3]; 3] = [
    [0.51512, 0.29198, 0.15710],
    [0.24120, 0.69225, 0.06657],
    [-0.00105, 0.04189, 0.78407],
];

const SRGB_TO_XYZ_D50: [[f64; 3]; 3] = [
    [0.43607, 0.38515, 0.14307],
    [0.22249, 0.71687, 0.06061],
    [0.01392, 0.09708, 0.71410],
];

/// How far two images are apart (PRD 20.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Difference {
    /// Peak signal-to-noise ratio of red, green and blue in dB. Infinite for equal images.
    pub psnr: f64,
    /// Mean structural similarity of the brightness. 1 for equal images.
    pub ssim: f64,
    /// CIEDE2000 of the pixels: 0 for equal colors, and about 1 for the smallest difference that people see.
    pub mean_color: f64,
    pub max_color: f64,
}

/// Compares two images of one size, both in the color space `space`.
pub fn compare(a: &RgbImage, b: &RgbImage, space: OutputSpace) -> Difference {
    assert_eq!(a.dimensions(), b.dimensions());
    let (mut sum, mut max) = (0.0, 0.0_f64);
    for (a, b) in a.pixels().zip(b.pixels()) {
        if a != b {
            let difference = ciede2000(lab(a.0, space), lab(b.0, space));
            sum += difference;
            max = max.max(difference);
        }
    }
    Difference {
        psnr: psnr(a, b),
        ssim: ssim(a, b),
        mean_color: sum / f64::from(a.width() * a.height()),
        max_color: max,
    }
}

fn psnr(a: &RgbImage, b: &RgbImage) -> f64 {
    let squares = a.iter().zip(b.iter());
    let sum: f64 = squares
        .map(|(a, b)| f64::from(a.abs_diff(*b)).powi(2))
        .sum();
    10.0 * (255.0_f64.powi(2) * a.len() as f64 / sum).log10()
}

/// The mean over square windows with equal weights, with the constants of the paper by Wang et al. (2004).
fn ssim(a: &RgbImage, b: &RgbImage) -> f64 {
    let starts = |size: u32| (0..=size.saturating_sub(WINDOW)).step_by(WINDOW_STEP as usize);
    let (mut sum, mut count) = (0.0, 0.0);
    for top in starts(a.height()) {
        for left in starts(a.width()) {
            sum += ssim_of_window(a, b, left, top);
            count += 1.0;
        }
    }
    sum / count
}

fn ssim_of_window(a: &RgbImage, b: &RgbImage, left: u32, top: u32) -> f64 {
    const C1: f64 = (0.01 * 255.0) * (0.01 * 255.0);
    const C2: f64 = (0.03 * 255.0) * (0.03 * 255.0);
    let brightness = |image: &RgbImage, x, y| {
        let [red, green, blue] = image.get_pixel(x, y).0.map(f64::from);
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    };
    let mut pairs = Vec::new();
    for y in top..(top + WINDOW).min(a.height()) {
        for x in left..(left + WINDOW).min(a.width()) {
            pairs.push((brightness(a, x, y), brightness(b, x, y)));
        }
    }
    let mean = |value: &dyn Fn(&(f64, f64)) -> f64| {
        pairs.iter().map(value).sum::<f64>() / pairs.len() as f64
    };
    let (mean_a, mean_b) = (mean(&|it| it.0), mean(&|it| it.1));
    let variance_a = mean(&|it| (it.0 - mean_a).powi(2));
    let variance_b = mean(&|it| (it.1 - mean_b).powi(2));
    let covariance = mean(&|it| (it.0 - mean_a) * (it.1 - mean_b));
    (2.0 * mean_a * mean_b + C1) * (2.0 * covariance + C2)
        / ((mean_a.powi(2) + mean_b.powi(2) + C1) * (variance_a + variance_b + C2))
}

/// CIE L*a*b* with a D50 white point.
fn lab(color: [u8; 3], space: OutputSpace) -> [f64; 3] {
    let to_xyz = match space {
        OutputSpace::DisplayP3 => DISPLAY_P3_TO_XYZ_D50,
        OutputSpace::Srgb => SRGB_TO_XYZ_D50,
    };
    let linear = color.map(|it| {
        let value = f64::from(it) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    let part = |row: usize| {
        let value: f64 = (0..3).map(|i| to_xyz[row][i] * linear[i]).sum();
        let ratio = value / D50[row];
        if ratio > (6.0_f64 / 29.0).powi(3) {
            ratio.cbrt()
        } else {
            ratio * (29.0_f64 / 6.0).powi(2) / 3.0 + 4.0 / 29.0
        }
    };
    let (x, y, z) = (part(0), part(1), part(2));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// The color difference CIEDE2000 with all weights 1, with the names and steps of Sharma et al. (2005).
fn ciede2000(first: [f64; 3], second: [f64; 3]) -> f64 {
    let ([l1, a1, b1], [l2, a2, b2]) = (first, second);
    let share = |chroma: f64| (chroma.powi(7) / (chroma.powi(7) + 25.0_f64.powi(7))).sqrt();
    let g = 0.5 * (1.0 - share((a1.hypot(b1) + a2.hypot(b2)) / 2.0));
    let (a1, a2) = (a1 * (1.0 + g), a2 * (1.0 + g));
    let (c1, c2) = (a1.hypot(b1), a2.hypot(b2));
    let hue = |a: f64, b: f64| b.atan2(a).to_degrees().rem_euclid(360.0);
    let (h1, h2) = (hue(a1, b1), hue(a2, b2));
    let has_hue = c1 * c2 != 0.0;

    let turn = match h2 - h1 {
        _ if !has_hue => 0.0,
        it if it > 180.0 => it - 360.0,
        it if it < -180.0 => it + 360.0,
        it => it,
    };
    let delta_l = l2 - l1;
    let delta_c = c2 - c1;
    let delta_h = 2.0 * (c1 * c2).sqrt() * (turn / 2.0).to_radians().sin();

    let l = (l1 + l2) / 2.0;
    let c = (c1 + c2) / 2.0;
    let h = match h1 + h2 {
        it if !has_hue => it,
        it if (h1 - h2).abs() <= 180.0 => it / 2.0,
        it if it < 360.0 => (it + 360.0) / 2.0,
        it => (it - 360.0) / 2.0,
    };
    let cos = |degrees: f64| degrees.to_radians().cos();
    let t = 1.0 - 0.17 * cos(h - 30.0) + 0.24 * cos(2.0 * h) + 0.32 * cos(3.0 * h + 6.0)
        - 0.20 * cos(4.0 * h - 63.0);
    let s_l = 1.0 + 0.015 * (l - 50.0).powi(2) / (20.0 + (l - 50.0).powi(2)).sqrt();
    let s_c = 1.0 + 0.045 * c;
    let s_h = 1.0 + 0.015 * c * t;
    let rotation = 60.0 * (-((h - 275.0) / 25.0).powi(2)).exp();
    let r_t = -2.0 * share(c) * rotation.to_radians().sin();

    let (l, c, h) = (delta_l / s_l, delta_c / s_c, delta_h / s_h);
    (l * l + c * c + h * h + r_t * c * h).sqrt()
}

#[cfg(test)]
mod tests;
