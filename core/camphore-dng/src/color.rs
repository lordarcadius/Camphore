use std::array::from_fn;

use camphore_devicepack::{ColorCalibration, Illuminant};

type Matrix = [[f64; 3]; 3];

/// The lowest and the highest temperature that a photo can have, in kelvin.
const TEMPERATURES: (f64, f64) = (1500.0, 25_000.0);

/// One of the lights that the camera was measured in.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub temperature_k: f64,
    /// From CIE XYZ to the colors of this camera, before white balance.
    pub to_camera: Matrix,
    /// From the colors of the camera, after white balance, to CIE XYZ with a D50 white point.
    pub forward: Matrix,
}

/// The color temperature in kelvin of a light source by its number in EXIF.
/// For lamps that EXIF gives a range, it is the middle.
pub fn light_source(number: f64) -> Option<f64> {
    Some(match number as u16 {
        1 | 4 | 9 | 20 => 5503.0,
        3 => 2850.0,
        10 | 21 => 6504.0,
        11 | 22 => 7504.0,
        12 => 6400.0,
        13 => 5050.0,
        2 | 14 => 4150.0,
        15 => 3525.0,
        16 => 2925.0,
        17 => 2856.0,
        18 => 4874.0,
        19 => 6774.0,
        23 => 5003.0,
        24 => 3200.0,
        _ => return None,
    })
}

/// The matrices for the pipeline, with the warmer light first. A single light counts for every temperature.
pub fn calibration(lights: &[Light; 2]) -> ColorCalibration {
    ColorCalibration {
        illuminants: lights.clone().map(|it| Illuminant {
            temperature_k: it.temperature_k,
            forward_matrix: it.forward,
        }),
    }
}

/// The color temperature in which `neutral` is the color of a gray surface.
/// - The matrix depends on the temperature and the temperature on the matrix (DNG 1.7.1, chapter 6).
/// - It halves the range until both fit. Repeating the formula can take very long if the two matrices are far apart.
pub fn temperature(neutral: [f64; 3], lights: &[Light; 2]) -> Option<f64> {
    let (mut low, mut high) = TEMPERATURES;
    while high - low > 0.1 {
        let middle = (low + high) / 2.0;
        if temperature_of(neutral, &mix(lights, middle))? > middle {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some((low + high) / 2.0)
}

/// Between two lights, the matrix changes with the inverse of the temperature. Outside, the nearest light counts.
fn mix([warm, cool]: &[Light; 2], temperature: f64) -> Matrix {
    let [warm_end, cool_end, place] =
        [warm.temperature_k, cool.temperature_k, temperature].map(f64::recip);
    let part = ((place - warm_end) / (cool_end - warm_end)).clamp(0.0, 1.0);
    from_fn(|row| {
        from_fn(|column| {
            let (from, to) = (warm.to_camera[row][column], cool.to_camera[row][column]);
            from + (to - from) * part
        })
    })
}

/// The correlated color temperature of the light, with the formula of McCamy (1992).
fn temperature_of(neutral: [f64; 3], to_camera: &Matrix) -> Option<f64> {
    let [x, y, z] = times(&inverse(to_camera)?, neutral);
    let sum = x + y + z;
    if !(x > 0.0 && y > 0.0 && sum.is_finite()) {
        return None;
    }
    let (x, y) = (x / sum, y / sum);
    let n = (x - 0.3320) / (0.1858 - y);
    let temperature = ((449.0 * n + 3525.0) * n + 6823.3) * n + 5520.33;
    temperature
        .is_finite()
        .then(|| temperature.clamp(TEMPERATURES.0, TEMPERATURES.1))
}

pub fn product(a: &Matrix, b: &Matrix) -> Matrix {
    from_fn(|row| from_fn(|column| (0..3).map(|i| a[row][i] * b[i][column]).sum()))
}

fn times(matrix: &Matrix, color: [f64; 3]) -> [f64; 3] {
    from_fn(|row| (0..3).map(|i| matrix[row][i] * color[i]).sum())
}

fn inverse(matrix: &Matrix) -> Option<Matrix> {
    let minor = |row: usize, column: usize| {
        let at = |i: usize, j: usize| matrix[(row + i) % 3][(column + j) % 3];
        at(1, 1) * at(2, 2) - at(1, 2) * at(2, 1)
    };
    let determinant: f64 = (0..3).map(|i| matrix[0][i] * minor(0, i)).sum();
    let is_usable = determinant.is_finite() && determinant.abs() > 1e-9;
    is_usable.then(|| from_fn(|row| from_fn(|column| minor(column, row) / determinant)))
}

#[cfg(test)]
mod tests;
