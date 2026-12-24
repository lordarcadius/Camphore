use crate::{Data, Image, Kind, Params, Stage, StageContext};

/// The mean of the frames (PRD 8.6).
/// - Only frames with the exposure of the first one count. In a longer exposure, clipped pixels would change the mean.
/// - The frames are not aligned, so everything that moved between them is blurred.
pub struct MeanMerge;

impl Stage for MeanMerge {
    fn id(&self) -> &'static str {
        "merge"
    }

    fn input(&self) -> Kind {
        Kind::LinearBurst
    }

    fn output(&self) -> Kind {
        Kind::LinearMosaic
    }

    fn halo(&self, _: &Params) -> Result<usize, String> {
        Ok(0)
    }

    fn run(&self, context: &StageContext, mut input: Data, _: &Params) -> Result<Data, String> {
        let frames = &context.shot.frames;
        let Image { width, height, .. } = input.images[0];
        context.shot.check(input.images.len(), width, height)?;
        let others = input.images.split_off(1);
        let mean = &mut input.images[0].samples;
        let mut count = 1.0;
        for (image, frame) in others.iter().zip(&frames[1..]) {
            if frame.exposure == frames[0].exposure {
                let samples = mean.iter_mut().zip(&image.samples);
                samples.for_each(|(sum, sample)| *sum += sample);
                count += 1.0;
            }
        }
        mean.iter_mut().for_each(|it| *it /= count);
        input.kind = Kind::LinearMosaic;
        Ok(input)
    }
}

#[cfg(test)]
mod tests;
