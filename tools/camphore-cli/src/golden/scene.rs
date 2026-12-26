use camphore_devicepack::{ColorCalibration, Illuminant};
use camphore_pipeline::{ColorFilter, Data, Frame, Image, Kind, ShadingMap, Shot};

const WIDTH: usize = 128;
const HEIGHT: usize = 96;

const BLACK: [f32; 4] = [64.0, 65.0, 63.0, 64.0];
const WHITE: f32 = 1023.0;
/// `merge` uses only the frames with the exposure of the first one, so the last frame must not change the result.
const EXPOSURES: [f32; 4] = [1.0, 1.0, 1.0, 2.0];
const WHITE_BALANCE: [f32; 3] = [1.9, 1.0, 1.6];
const FILTER: [usize; 4] = [0, 1, 1, 2];

/// Pixels with a wrong value, and the value. The shot does not list the last one.
const BROKEN: [(usize, usize, f32); 3] = [(20, 20, WHITE), (75, 70, 0.0), (101, 36, WHITE)];

const PATCHES: [[f32; 3]; 8] = [
    [1.0, 1.0, 1.0],
    [1.0, 0.25, 0.2],
    [0.3, 1.0, 0.3],
    [0.2, 0.35, 1.0],
    [1.0, 0.85, 0.15],
    [0.9, 0.25, 0.8],
    [0.2, 0.85, 0.9],
    [1.0, 0.65, 0.5],
];

/// A burst of an invented camera and scene, until there are bursts of a real phone (CAL-005).
/// - It has something to do for every stage: black level, lens shading, broken pixels, noise, colors and clipped light.
/// - Whole numbers, sums, products and square roots only, so that it is the same on every computer.
pub fn burst() -> (Shot, Data) {
    let light = |temperature_k, forward_matrix| Illuminant {
        temperature_k,
        forward_matrix,
    };
    let shot = Shot {
        color_filter: ColorFilter::Rggb,
        defects: BROKEN[..2].iter().map(|(x, y, _)| (*x, *y)).collect(),
        frames: EXPOSURES.map(frame).into(),
        white_balance: WHITE_BALANCE,
        temperature_k: 4200.0,
        calibration: ColorCalibration {
            illuminants: [
                light(
                    2850.0,
                    [
                        [0.71, 0.19, 0.0642],
                        [0.29, 0.74, -0.03],
                        [0.02, -0.11, 0.9149],
                    ],
                ),
                light(
                    6500.0,
                    [
                        [0.64, 0.23, 0.0942],
                        [0.26, 0.79, -0.05],
                        [0.01, -0.06, 0.8749],
                    ],
                ),
            ],
        },
    };
    let images = EXPOSURES.iter().enumerate();
    let data = Data {
        kind: Kind::SensorBurst,
        images: images.map(|(i, it)| image(i, *it)).collect(),
    };
    (shot, data)
}

fn frame(exposure: f32) -> Frame {
    let points = (0..9)
        .map(|i| [0, 1, 2, 3].map(|it| shading((i % 3) as f32 / 2.0, (i / 3) as f32 / 2.0, it)));
    Frame {
        black: BLACK,
        white: WHITE,
        shading: Some(ShadingMap {
            columns: 3,
            rows: 3,
            gains: points.collect(),
        }),
        exposure,
    }
}

/// The gain at a place from 0 to 1 for red, green in even rows, green in odd rows, and blue.
fn shading(across: f32, down: f32, channel: usize) -> f32 {
    1.0 + [0.30, 0.20, 0.21, 0.25][channel] * across + 0.1 * down
}

/// What the sensor gives for one frame.
fn image(index: usize, exposure: f32) -> Image {
    let mut samples = Vec::with_capacity(WIDTH * HEIGHT);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let position = y % 2 * 2 + x % 2;
            let color = FILTER[position];
            let channel = [0, 1 + y % 2, 3][color];
            let (across, down) = (
                x as f32 / (WIDTH - 1) as f32,
                y as f32 / (HEIGHT - 1) as f32,
            );
            let light = surface(x, y)[color] * exposure
                / (WHITE_BALANCE[color] * shading(across, down, channel));
            let signal = light * (WHITE - BLACK[position]);
            let noise = noise((index * HEIGHT + y) * WIDTH + x) * (2.0 + signal / 4.0).sqrt();
            samples.push((BLACK[position] + signal + noise).round().clamp(0.0, WHITE));
        }
    }
    for (x, y, value) in BROKEN {
        samples[y * WIDTH + x] = value;
    }
    Image {
        width: WIDTH,
        height: HEIGHT,
        samples,
    }
}

/// The scene in the colors of the camera after white balance. A gray surface has three equal numbers.
/// - Top half: eight colors, each bright, medium and dark.
/// - Below it: a gray ramp to more light than the sensor can hold.
/// - Bottom: stripes that get wider, and a slanted edge.
fn surface(x: usize, y: usize) -> [f32; 3] {
    match (x, y) {
        (_, 0..48) => PATCHES[x / 16].map(|it| it * [0.7, 0.25, 0.05][y / 16]),
        (_, 48..64) => [x as f32 / (WIDTH - 1) as f32 * 1.4; 3],
        (0..64, _) => {
            let half = x / 16 + 1;
            [if (x / half).is_multiple_of(2) {
                0.6
            } else {
                0.1
            }; 3]
        }
        _ => {
            let distance = x as f32 - 96.0 - (y as f32 - 80.0) / 8.0;
            [0.05 + 0.55 * (distance + 0.5).clamp(0.0, 1.0); 3]
        }
    }
}

/// A number that looks random, with mean 0 and variance 1, and is always the same for one `index`.
fn noise(index: usize) -> f32 {
    let uniform = |i: u32| {
        let mut hash = index as u32 * 4 + i;
        for (shift, factor) in [(16, 0x21F0_AAAD), (15, 0xD35A_2D97)] {
            hash = (hash ^ (hash >> shift)).wrapping_mul(factor);
        }
        (hash ^ (hash >> 15)) as f32 / 4_294_967_296.0
    };
    ((0..4).map(uniform).sum::<f32>() - 2.0) * 3.0_f32.sqrt()
}
