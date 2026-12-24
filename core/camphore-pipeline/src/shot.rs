use camphore_devicepack::ColorCalibration;

/// What the camera and the device pack say about the RAW frames of one shot.
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub color_filter: ColorFilter,
    /// Column and row of the pixels that are known to be broken. All of them are inside the image.
    pub defects: Vec<(usize, usize)>,
    /// One for each image of the burst, in the same order.
    pub frames: Vec<Frame>,
    /// Factors for red, green and blue that make a gray surface gray. Only their ratio counts.
    pub white_balance: [f32; 3],
    /// Color temperature of the light in kelvin. It chooses between the two matrices of `calibration`.
    pub temperature_k: f64,
    /// The colors of the lens, from a confirmed device pack or from the phone itself.
    pub calibration: ColorCalibration,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// What the sensor gives without light: top left, top right, bottom left and bottom right pixel of the color filter pattern.
    pub black: [f32; 4],
    /// The value at which the sensor clips.
    pub white: f32,
    pub shading: Option<ShadingMap>,
    /// Exposure time times sensitivity. The unit does not matter, because only the ratio between frames counts.
    pub exposure: f32,
}

/// Gains that make the corners of an image as bright as its center.
#[derive(Debug, Clone, PartialEq)]
pub struct ShadingMap {
    pub columns: usize,
    pub rows: usize,
    /// Row by row. Each point has the gains of red, green in even rows, green in odd rows, and blue.
    pub gains: Vec<[f32; 4]>,
}

/// The colors of the top left 2x2 pixels in reading order. The pattern repeats over the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorFilter {
    Rggb,
    Grbg,
    Gbrg,
    Bggr,
}

impl ColorFilter {
    /// The color of a pixel: 0 is red, 1 is green, 2 is blue.
    pub(crate) fn color(self, x: usize, y: usize) -> usize {
        let pattern = match self {
            Self::Rggb => [0, 1, 1, 2],
            Self::Grbg => [1, 0, 2, 1],
            Self::Gbrg => [1, 2, 0, 1],
            Self::Bggr => [2, 1, 1, 0],
        };
        pattern[pattern_position(x, y)]
    }
}

/// The place of a pixel in the 2x2 color filter pattern, in reading order.
pub(crate) fn pattern_position(x: usize, y: usize) -> usize {
    y % 2 * 2 + x % 2
}

impl Shot {
    /// Says what is wrong if this does not fit a burst of `count` images of `width` x `height`.
    pub(crate) fn check(&self, count: usize, width: usize, height: usize) -> Result<(), String> {
        if self.frames.len() != count {
            let frames = self.frames.len();
            return Err(format!("{count} images with the data of {frames} frames"));
        }
        for (i, frame) in self.frames.iter().enumerate() {
            frame.check().map_err(|it| format!("frame {i}: {it}"))?;
        }
        match self
            .defects
            .iter()
            .find(|(x, y)| *x >= width || *y >= height)
        {
            Some((x, y)) => Err(format!("defect at {x}, {y} is outside the image")),
            None => Ok(()),
        }
    }
}

impl Frame {
    fn check(&self) -> Result<(), String> {
        let Self {
            black,
            white,
            shading,
            exposure,
        } = self;
        if !white.is_finite() || !black.iter().all(|it| it.is_finite() && it < white) {
            return Err(format!("black level {black:?} with white level {white}"));
        }
        if !is_positive(*exposure) {
            return Err(format!("exposure {exposure}"));
        }
        if let Some(ShadingMap {
            columns,
            rows,
            gains,
        }) = shading
        {
            if gains.is_empty() || gains.len() != columns * rows {
                let count = gains.len();
                return Err(format!(
                    "shading map of {columns}x{rows} with {count} points"
                ));
            }
            if !gains.iter().flatten().all(|it| is_positive(*it)) {
                return Err("shading map with a gain that is not positive".to_owned());
            }
        }
        Ok(())
    }
}

fn is_positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}
