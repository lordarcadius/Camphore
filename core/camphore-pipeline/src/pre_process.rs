use crate::shot::pattern_position;
use crate::{ColorFilter, Data, Frame, Image, Kind, Params, ShadingMap, Stage, StageContext};

/// Offsets of the closest pixels that have the same color in every color filter pattern.
const AROUND: [(isize, isize); 8] = [
    (-2, -2),
    (0, -2),
    (2, -2),
    (-2, 0),
    (2, 0),
    (-2, 2),
    (0, 2),
    (2, 2),
];

/// Turns the numbers of the sensor into linear light, the same scale for all frames (PRD 8.2).
/// - Subtracts black, replaces broken pixels, then applies the lens shading and the exposure of each frame.
/// - The first frame keeps its exposure, the others are scaled to it.
/// - Nothing is cut off. Noise below black must stay, or the mean of many frames is too bright in the shadows.
pub struct PreProcess;

impl Stage for PreProcess {
    fn id(&self) -> &'static str {
        "preProcess"
    }

    fn input(&self) -> Kind {
        Kind::SensorBurst
    }

    fn output(&self) -> Kind {
        Kind::LinearBurst
    }

    /// A pixel depends on its neighbors, and whether one of them is broken depends on its own neighbors.
    fn halo(&self, _: &Params) -> Result<usize, String> {
        Ok(4)
    }

    fn run(
        &self,
        context: &StageContext,
        mut input: Data,
        params: &Params,
    ) -> Result<Data, String> {
        let shot = context.shot;
        let threshold = params.get("defectThreshold")?;
        let Image { width, height, .. } = input.images[0];
        shot.check(input.images.len(), width, height)?;
        for (image, frame) in input.images.iter_mut().zip(&shot.frames) {
            subtract_black(image, frame);
            replace_defects(image, &shot.defects, threshold);
            if let Some(map) = &frame.shading {
                correct_shading(image, map, shot.color_filter);
            }
            let scale = shot.frames[0].exposure / frame.exposure;
            image.samples.iter_mut().for_each(|it| *it *= scale);
        }
        input.kind = Kind::LinearBurst;
        Ok(input)
    }
}

/// Black becomes 0, the level at which the sensor clips becomes 1.
fn subtract_black(image: &mut Image, frame: &Frame) {
    for (y, row) in image.samples.chunks_exact_mut(image.width).enumerate() {
        for (x, sample) in row.iter_mut().enumerate() {
            let black = frame.black[pattern_position(x, y)];
            *sample = (*sample - black) / (frame.white - black);
        }
    }
}

/// Gives broken pixels the median of their neighbors.
/// - Broken are the pixels in `listed`, and those that are brighter or darker than all their neighbors by more than `threshold`.
/// - A threshold of 1 searches for none. Two broken neighbors hide each other from the search.
/// - Broken neighbors do not count. Without a good neighbor, a pixel stays as it is.
fn replace_defects(image: &mut Image, listed: &[(usize, usize)], threshold: f32) {
    let mut broken = vec![false; image.samples.len()];
    let mut all: Vec<usize> = listed.iter().map(|(x, y)| y * image.width + x).collect();
    all.iter().for_each(|i| broken[*i] = true);
    if threshold < 1.0 {
        let found = (0..broken.len()).filter(|i| {
            let sample = image.samples[*i];
            let near = good_neighbors(image, &broken, *i);
            let (min, max) = (near.clone().reduce(f32::min), near.reduce(f32::max));
            !broken[*i]
                && (max.is_some_and(|it| sample - it > threshold)
                    || min.is_some_and(|it| it - sample > threshold))
        });
        let found: Vec<usize> = found.collect();
        found.iter().for_each(|i| broken[*i] = true);
        all.extend(found);
    }
    for i in all {
        let mut near: Vec<f32> = good_neighbors(image, &broken, i).collect();
        near.sort_by(f32::total_cmp);
        if !near.is_empty() {
            image.samples[i] = (near[(near.len() - 1) / 2] + near[near.len() / 2]) / 2.0;
        }
    }
}

fn good_neighbors<'a>(
    image: &'a Image,
    broken: &'a [bool],
    i: usize,
) -> impl Iterator<Item = f32> + Clone + 'a {
    let (x, y) = (i % image.width, i / image.width);
    AROUND.iter().filter_map(move |(dx, dy)| {
        let x = x.checked_add_signed(*dx).filter(|it| *it < image.width)?;
        let y = y.checked_add_signed(*dy).filter(|it| *it < image.height)?;
        let i = y * image.width + x;
        (!broken[i]).then(|| image.samples[i])
    })
}

/// The corners of the map lie on the corner pixels. Between its points, the gain changes in a straight line.
fn correct_shading(image: &mut Image, map: &ShadingMap, color_filter: ColorFilter) {
    let (width, height) = (image.width, image.height);
    for (y, row) in image.samples.chunks_exact_mut(width).enumerate() {
        let (top, bottom, down) = between(y, height, map.rows);
        for (x, sample) in row.iter_mut().enumerate() {
            let (left, right, across) = between(x, width, map.columns);
            let channel = match color_filter.color(x, y) {
                0 => 0,
                1 => 1 + y % 2,
                _ => 3,
            };
            let gain = |row: usize, column: usize| map.gains[row * map.columns + column][channel];
            let upper = mix(gain(top, left), gain(top, right), across);
            let lower = mix(gain(bottom, left), gain(bottom, right), across);
            *sample *= mix(upper, lower, down);
        }
    }
}

/// The two points of the map around a pixel, and how far the pixel is on the way from the first to the second.
fn between(pixel: usize, pixels: usize, points: usize) -> (usize, usize, f32) {
    let last = (pixels - 1).max(1);
    let place = pixel * (points - 1);
    let first = place / last;
    let second = (first + 1).min(points - 1);
    (first, second, (place % last) as f32 / last as f32)
}

fn mix(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}

#[cfg(test)]
mod tests;
