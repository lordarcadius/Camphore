/// What travels from one stage to the next. A stage names the kind that it takes and the kind that it gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// RAW frames in the numbers of the sensor, one sample per pixel in the color filter pattern.
    /// They show the area `preCorrectionActiveArraySize` of Camera2 and nothing around it.
    SensorBurst,
    /// RAW frames in linear light with the exposure of the first frame. Black is 0, and noise can be below it.
    /// The sensor clips at 1 times the gains for lens shading and exposure, so not at the same level everywhere.
    LinearBurst,
    /// One RAW image in linear light, with the levels of `LinearBurst`.
    LinearMosaic,
    /// One image in linear light with the red, green and blue of the camera.
    CameraRgb,
    /// One image in linear Rec.2020 RGB, the working space of PRD 9.1. Values can be below 0 or above 1.
    WorkingRgb,
}

impl Kind {
    pub fn is_burst(self) -> bool {
        matches!(self, Self::SensorBurst | Self::LinearBurst)
    }

    /// Samples of one pixel.
    pub fn channels(self) -> usize {
        match self {
            Self::SensorBurst | Self::LinearBurst | Self::LinearMosaic => 1,
            Self::CameraRgb | Self::WorkingRgb => 3,
        }
    }
}

/// Rows from top to bottom, pixels from left to right, the samples of one pixel together.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub samples: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Data {
    pub kind: Kind,
    /// All of one size. Exactly one, if `kind` is not a burst.
    pub images: Vec<Image>,
}

impl Data {
    /// Says what is wrong if this is not a complete `expected`.
    pub(crate) fn check(&self, expected: Kind) -> Result<(), String> {
        let Self { kind, images } = self;
        if *kind != expected {
            return Err(format!("{kind:?} instead of {expected:?}"));
        }
        if images.is_empty() || (images.len() > 1 && !kind.is_burst()) {
            return Err(format!("{kind:?} with {} images", images.len()));
        }
        for Image {
            width,
            height,
            samples,
        } in images
        {
            if (*width, *height) != (images[0].width, images[0].height) {
                return Err(format!("{kind:?} with images of different sizes"));
            }
            if samples.is_empty() || samples.len() != width * height * kind.channels() {
                let count = samples.len();
                return Err(format!("{kind:?} of {width}x{height} with {count} samples"));
            }
        }
        Ok(())
    }
}
