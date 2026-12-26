use camphore_pipeline::ShadingMap;

use crate::DngError;

const FIX_BAD_PIXELS: u32 = 5;
const GAIN_MAP: u32 = 9;

/// One step that the writer of the file wants the reader to do.
pub struct Opcode<'a> {
    id: u32,
    data: &'a [u8],
}

/// Splits a list of opcodes. It is big endian in every file.
pub fn parse(list: &[u8]) -> Result<Vec<Opcode<'_>>, DngError> {
    let mut rest = Reader(list);
    let count = rest.integer()?;
    let mut opcodes = Vec::new();
    for _ in 0..count {
        let id = rest.integer()?;
        let (_version, _flags) = (rest.integer()?, rest.integer()?);
        let size = rest.integer()? as usize;
        let data = rest.take(size)?;
        opcodes.push(Opcode { id, data });
    }
    Ok(opcodes)
}

/// The lens shading from the gain maps of the four pixels in the color filter pattern, and the opcodes that are left out.
/// `colors` is the pattern: 0 is red, 1 is green, 2 is blue.
pub fn shading(
    opcodes: &[Opcode],
    colors: [usize; 4],
    width: usize,
    height: usize,
) -> Result<(Option<ShadingMap>, Vec<String>), DngError> {
    let left_out = opcodes.iter().filter(|it| it.id != GAIN_MAP);
    let left_out = left_out.map(Opcode::name).collect();
    let maps = opcodes.iter().filter(|it| it.id == GAIN_MAP);
    let maps: Vec<GainMap> = maps
        .map(|it| GainMap::read(it.data, width, height))
        .collect::<Result<_, _>>()?;
    let Some(first) = maps.first() else {
        return Ok((None, left_out));
    };
    let (columns, rows) = (first.columns, first.rows);
    let mut gains = vec![[0.0; 4]; columns * rows];
    let mut is_set = [false; 4];
    for map in &maps {
        if (map.columns, map.rows) != (columns, rows) {
            return Err(not_supported("gain maps of different sizes"));
        }
        let channel = match colors[map.top * 2 + map.left] {
            0 => 0,
            1 => 1 + map.top,
            _ => 3,
        };
        is_set[channel] = true;
        for (point, gain) in gains.iter_mut().zip(&map.gains) {
            point[channel] = *gain;
        }
    }
    if maps.len() != 4 || is_set != [true; 4] {
        return Err(not_supported("gain maps that are not one for each color"));
    }
    let map = ShadingMap {
        columns,
        rows,
        gains,
    };
    Ok((Some(map), left_out))
}

impl Opcode<'_> {
    /// What it does, for the list of things that are left out.
    pub fn name(&self) -> String {
        match self.id {
            1..=3 | 14 => "the correction of the lens distortion".to_owned(),
            // Android writes column and row, but the specification says row and column.
            FIX_BAD_PIXELS => "the list of broken pixels".to_owned(),
            id => format!("opcode {id}"),
        }
    }
}

/// The gains of every second pixel in every second row, starting at `top` and `left`.
struct GainMap {
    top: usize,
    left: usize,
    rows: usize,
    columns: usize,
    gains: Vec<f32>,
}

impl GainMap {
    /// Takes only maps like those of Android, whose corner points lie on the corners of the image.
    fn read(data: &[u8], width: usize, height: usize) -> Result<Self, DngError> {
        let mut data = Reader(data);
        let mut next = || data.integer().map(|it| it as usize);
        let [top, left, bottom, right] = [next()?, next()?, next()?, next()?];
        let planes = [next()?, next()?];
        let pitch = [next()?, next()?];
        let (rows, columns) = (next()?, next()?);
        let spacing = [data.double()?, data.double()?];
        let origin = [data.double()?, data.double()?];
        let map_planes = data.integer()?;

        let is_bayer = top < 2 && left < 2 && pitch == [2, 2] && planes == [0, 1];
        // Older versions of Android give the last pixel, newer ones the first after it.
        let covers_image = bottom + 1 >= height && right + 1 >= width;
        let reaches_end = |points: usize, spacing: f64| {
            points == 1 || ((points as f64 - 1.0) * spacing - 1.0).abs() < 1e-3
        };
        let starts_at_edge = origin.iter().all(|it| it.abs() < 1e-3);
        if !is_bayer
            || map_planes != 1
            || !covers_image
            || !starts_at_edge
            || !reaches_end(rows, spacing[0])
            || !reaches_end(columns, spacing[1])
        {
            return Err(not_supported("a gain map for another part of the image"));
        }
        let size = rows.checked_mul(columns).and_then(|it| it.checked_mul(4));
        let gains = data.take(size.ok_or_else(too_short)?)?;
        let gains = gains.as_chunks::<4>().0.iter();
        let gains: Vec<f32> = gains.map(|it| f32::from_be_bytes(*it)).collect();
        if gains.is_empty() || !gains.iter().all(|it| it.is_finite() && *it > 0.0) {
            return Err(DngError::Broken("a gain map with a wrong gain".to_owned()));
        }
        Ok(Self {
            top,
            left,
            rows,
            columns,
            gains,
        })
    }
}

/// Takes big endian numbers from the front.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8], DngError> {
        let (taken, rest) = self.0.split_at_checked(size).ok_or_else(too_short)?;
        self.0 = rest;
        Ok(taken)
    }

    fn integer(&mut self) -> Result<u32, DngError> {
        let bytes = self.take(4)?.try_into();
        bytes.map(u32::from_be_bytes).map_err(|_| too_short())
    }

    fn double(&mut self) -> Result<f64, DngError> {
        let bytes = self.take(8)?.try_into();
        bytes.map(f64::from_be_bytes).map_err(|_| too_short())
    }
}

fn too_short() -> DngError {
    DngError::Broken("a list of opcodes is too short".to_owned())
}

fn not_supported(message: &str) -> DngError {
    DngError::NotSupported(message.to_owned())
}
