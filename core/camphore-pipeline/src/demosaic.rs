use crate::{Data, Image, Kind, Params, Stage, StageContext};

/// The simple demosaic of Phase 1 (PRD 8.6), bilinear.
/// - A pixel keeps its own color. The other two are the mean of the pixels of that color in the 3x3 pixels around it.
/// - At the border, only the pixels inside the image count.
pub struct BilinearDemosaic;

impl Stage for BilinearDemosaic {
    fn id(&self) -> &'static str {
        "demosaic"
    }

    fn input(&self) -> Kind {
        Kind::LinearMosaic
    }

    fn output(&self) -> Kind {
        Kind::CameraRgb
    }

    fn halo(&self, _: &Params) -> Result<usize, String> {
        Ok(1)
    }

    fn run(&self, context: &StageContext, mut input: Data, _: &Params) -> Result<Data, String> {
        let color_filter = context.shot.color_filter;
        let Image {
            width,
            height,
            samples,
        } = &mut input.images[0];
        if *width < 2 || *height < 2 {
            return Err(format!("{width}x{height} pixels do not have all colors"));
        }
        let mut rgb = Vec::with_capacity(samples.len() * 3);
        for y in 0..*height {
            for x in 0..*width {
                let (mut sums, mut counts) = ([0.0; 3], [0.0; 3]);
                for near_y in y.saturating_sub(1)..(y + 2).min(*height) {
                    for near_x in x.saturating_sub(1)..(x + 2).min(*width) {
                        let color = color_filter.color(near_x, near_y);
                        sums[color] += samples[near_y * *width + near_x];
                        counts[color] += 1.0;
                    }
                }
                let own = color_filter.color(x, y);
                (sums[own], counts[own]) = (samples[y * *width + x], 1.0);
                rgb.extend((0..3).map(|color| sums[color] / counts[color]));
            }
        }
        *samples = rgb;
        input.kind = Kind::CameraRgb;
        Ok(input)
    }
}

#[cfg(test)]
mod tests;
