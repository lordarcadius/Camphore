use std::array::from_fn;

use camphore_devicepack::ColorCalibration;

use crate::{Data, Kind, Params, Stage, StageContext};

/// From CIE XYZ with a D50 white point to linear Rec.2020 with its D65 white point, with the Bradford adaptation.
const XYZ_TO_REC2020: [[f64; 3]; 3] = [
    [1.6472324, -0.3936125, -0.2359668],
    [-0.6826173, 1.6476124, 0.0128103],
    [0.0296815, -0.0629493, 1.2538858],
];

/// White balance and color matrix: from the colors of the camera to the working space (PRD 8.2 and 9.1).
/// - The smallest gain becomes 1, so all colors of a clipped pixel are at 1 or above. Limited to 1, it is white and not pink.
/// - Values below 0 stay, because they are noise around black.
pub struct WhiteBalance;

impl Stage for WhiteBalance {
    fn id(&self) -> &'static str {
        "whiteBalance"
    }

    fn input(&self) -> Kind {
        Kind::CameraRgb
    }

    fn output(&self) -> Kind {
        Kind::WorkingRgb
    }

    fn halo(&self, _: &Params) -> Result<usize, String> {
        Ok(0)
    }

    fn run(&self, context: &StageContext, mut input: Data, _: &Params) -> Result<Data, String> {
        let shot = context.shot;
        let gains = shot.white_balance;
        if !gains.iter().all(|it| it.is_finite() && *it > 0.0) {
            return Err(format!("white balance {gains:?}"));
        }
        let smallest = gains.into_iter().fold(f32::INFINITY, f32::min);
        let gains = gains.map(|it| it / smallest);
        let matrix = matrix(&shot.calibration, shot.temperature_k)?;
        for pixel in input.images[0].samples.as_chunks_mut::<3>().0 {
            let [r, g, b]: [f32; 3] = from_fn(|i| (pixel[i] * gains[i]).min(1.0));
            for (sample, row) in pixel.iter_mut().zip(&matrix) {
                *sample = row[0] * r + row[1] * g + row[2] * b;
            }
        }
        input.kind = Kind::WorkingRgb;
        Ok(input)
    }
}

/// From white balanced camera colors to linear Rec.2020.
/// - Between its two lights, the calibration changes with the inverse of the color temperature. Outside, the nearest light counts.
/// - Each row adds up to 1, so that gray stays gray. In a calibration, that is only nearly true.
fn matrix(calibration: &ColorCalibration, temperature_k: f64) -> Result<[[f32; 3]; 3], String> {
    let [warm, cool] = &calibration.illuminants;
    let temperatures = [warm.temperature_k, cool.temperature_k, temperature_k];
    let is_usable = temperatures.iter().all(|it| it.is_finite() && *it > 0.0);
    if !is_usable || warm.temperature_k >= cool.temperature_k {
        return Err(format!("color temperatures {temperatures:?}"));
    }
    let [warm_end, cool_end, place] = temperatures.map(f64::recip);
    let part = ((place - warm_end) / (cool_end - warm_end)).clamp(0.0, 1.0);
    let to_xyz = |row: usize, column: usize| {
        let (from, to) = (
            warm.forward_matrix[row][column],
            cool.forward_matrix[row][column],
        );
        from + (to - from) * part
    };
    let mut matrix = [[0.0; 3]; 3];
    for (row, from_xyz) in matrix.iter_mut().zip(XYZ_TO_REC2020) {
        let factors: [f64; 3] =
            from_fn(|column| (0..3).map(|i| from_xyz[i] * to_xyz(i, column)).sum());
        let sum: f64 = factors.iter().sum();
        if !sum.is_finite() || sum <= 0.0 {
            return Err("color matrix without a usable white".to_owned());
        }
        *row = factors.map(|it| (it / sum) as f32);
    }
    Ok(matrix)
}

#[cfg(test)]
mod tests;
