use crate::{Data, Kind, Params, Stage, StageContext};

/// The global part of exposure and tone (PRD 8.2). The result is still linear.
/// - All colors of a pixel get the same factor, which depends on the brightest of them. So their ratio stays.
/// - First the exposure, then the roll-off of the highlights, then the lift of the shadows.
/// - The roll-off only takes back what the exposure adds. Colors above 1 from the color matrix do not get darker.
/// - A pixel without a value above 0 is noise around black and gets the factor of black.
pub struct GlobalTone;

impl Stage for GlobalTone {
    fn id(&self) -> &'static str {
        "tone"
    }

    fn input(&self) -> Kind {
        Kind::WorkingRgb
    }

    fn output(&self) -> Kind {
        Kind::WorkingRgb
    }

    fn halo(&self, _: &Params) -> Result<usize, String> {
        Ok(0)
    }

    fn run(&self, _: &StageContext, mut input: Data, params: &Params) -> Result<Data, String> {
        let exposure_bias: f64 = params.get("exposureBias")?;
        let shadow_lift: f32 = params.get("shadowLift")?;
        let highlight_rolloff: f32 = params.get("highlightRolloff")?;
        let exposure = exposure_bias.exp2() as f32;
        let knee = 1.0 - highlight_rolloff / 2.0;
        let white = exposure.max(1.0);
        for pixel in input.images[0].samples.as_chunks_mut::<3>().0 {
            let brightest = pixel.iter().copied().fold(0.0, f32::max);
            let least = brightest * exposure.min(1.0);
            let toned = roll_off(brightest * exposure, knee, white).max(least);
            let scale = if brightest > 0.0 {
                toned / brightest
            } else {
                exposure
            };
            let factor = scale * lift(toned, shadow_lift);
            pixel.iter_mut().for_each(|it| *it *= factor);
        }
        Ok(input)
    }
}

/// Compresses the highlights so that `white` becomes 1.
/// - Up to `knee` nothing changes. There, the curve goes on with the same slope.
/// - It is the curve of Reinhard with a white point, for the part above the knee.
fn roll_off(value: f32, knee: f32, white: f32) -> f32 {
    if value <= knee {
        return value;
    }
    if value >= white || knee >= 1.0 {
        return value.min(1.0);
    }
    let range = 1.0 - knee;
    let (place, end) = ((value - knee) / range, (white - knee) / range);
    knee + range * place * (1.0 + place / (end * end)) / (1.0 + place)
}

/// The factor that makes shadows brighter: at most 4 for black, and 1 from white on.
/// With the power of 8, a brighter pixel stays brighter than a darker one at every strength.
fn lift(value: f32, strength: f32) -> f32 {
    let square = |it: f32| it * it;
    1.0 + 3.0 * strength * square(square(square((1.0 - value).max(0.0))))
}

#[cfg(test)]
mod tests;
