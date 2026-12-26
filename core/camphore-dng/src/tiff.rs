use std::collections::BTreeMap;

use crate::DngError;

/// A TIFF file, the container of DNG. Every read checks that it stays inside the file.
#[derive(Clone, Copy)]
pub struct Tiff<'a> {
    bytes: &'a [u8],
    is_big_endian: bool,
}

/// One list of tags.
pub struct Directory<'a> {
    is_big_endian: bool,
    /// The type and the data by the number of the tag. No data if it lies outside of the file.
    tags: BTreeMap<u16, (u16, Option<&'a [u8]>)>,
}

impl<'a> Tiff<'a> {
    /// Opens the file and reads its first directory.
    pub fn open(bytes: &'a [u8]) -> Result<(Self, Directory<'a>), DngError> {
        let not_a_dng = |message: &str| DngError::NotADng(message.to_owned());
        let is_big_endian = match bytes.get(..2) {
            Some(b"II") => false,
            Some(b"MM") => true,
            _ => return Err(not_a_dng("no TIFF header")),
        };
        let tiff = Self {
            bytes,
            is_big_endian,
        };
        match tiff.slice(2, 2).map(|it| integer(it, is_big_endian)) {
            Some(42) => {}
            Some(43) => return Err(DngError::NotSupported("a BigTIFF file".to_owned())),
            _ => return Err(not_a_dng("no TIFF header")),
        }
        let first = tiff.slice(4, 4).ok_or_else(|| not_a_dng("too short"))?;
        let first = tiff.directory(integer(first, is_big_endian) as usize)?;
        Ok((tiff, first))
    }

    pub fn directory(&self, offset: usize) -> Result<Directory<'a>, DngError> {
        let outside = || DngError::Broken(format!("the directory at {offset} is not complete"));
        let number = |it: &[u8]| integer(it, self.is_big_endian) as usize;
        let count = number(self.slice(offset, 2).ok_or_else(outside)?);
        let list = self.slice(offset + 2, count * 12).ok_or_else(outside)?;
        let mut tags = BTreeMap::new();
        for entry in list.as_chunks::<12>().0 {
            let (tag, kind) = (number(&entry[..2]) as u16, number(&entry[2..4]) as u16);
            let Some(size) = size_of(kind) else { continue };
            let size = size.checked_mul(number(&entry[4..8]));
            let data = match size {
                Some(size) if size <= 4 => Some(&entry[8..8 + size]),
                Some(size) => self.slice(number(&entry[8..12]), size),
                None => None,
            };
            tags.insert(tag, (kind, data));
        }
        Ok(Directory {
            is_big_endian: self.is_big_endian,
            tags,
        })
    }

    pub fn slice(&self, offset: usize, size: usize) -> Option<&'a [u8]> {
        self.bytes.get(offset..offset.checked_add(size)?)
    }

    /// Numbers of 16 bits in the byte order of the file.
    pub fn samples(&self, bytes: &[u8]) -> impl Iterator<Item = u16> {
        let is_big_endian = self.is_big_endian;
        let pairs = bytes.as_chunks::<2>().0.iter().copied();
        pairs.map(move |it| {
            if is_big_endian {
                u16::from_be_bytes(it)
            } else {
                u16::from_le_bytes(it)
            }
        })
    }
}

impl<'a> Directory<'a> {
    pub fn has(&self, tag: u16) -> bool {
        self.tags.contains_key(&tag)
    }

    pub fn bytes(&self, tag: u16) -> Result<Option<&'a [u8]>, DngError> {
        match self.tags.get(&tag) {
            None => Ok(None),
            Some((_, Some(data))) => Ok(Some(data)),
            Some((_, None)) => Err(broken(tag, "lies outside of the file")),
        }
    }

    /// The numbers of a tag, whatever their type. 64 bits hold each of them exactly, except for some fractions.
    pub fn numbers(&self, tag: u16) -> Result<Option<Vec<f64>>, DngError> {
        let Some(data) = self.bytes(tag)? else {
            return Ok(None);
        };
        let kind = self.tags[&tag].0;
        let size = size_of(kind).unwrap_or(1);
        let unsigned = |it: &[u8]| integer(it, self.is_big_endian);
        let signed = |it: &[u8]| unsigned(it) as u32 as i32;
        let value = |it: &[u8]| match kind {
            1 | 3 | 4 | 7 | 13 => unsigned(it) as f64,
            6 => f64::from(unsigned(it) as u8 as i8),
            8 => f64::from(unsigned(it) as u16 as i16),
            9 => f64::from(signed(it)),
            5 => unsigned(&it[..4]) as f64 / unsigned(&it[4..]) as f64,
            10 => f64::from(signed(&it[..4])) / f64::from(signed(&it[4..])),
            11 => f64::from(f32::from_bits(unsigned(it) as u32)),
            12 => f64::from_bits(unsigned(it)),
            _ => f64::NAN,
        };
        let values: Vec<f64> = data.chunks_exact(size).map(value).collect();
        if values.iter().any(|it| !it.is_finite()) {
            return Err(broken(tag, "has something else than numbers"));
        }
        Ok(Some(values))
    }

    /// Exactly `N` numbers.
    pub fn array<const N: usize>(&self, tag: u16) -> Result<Option<[f64; N]>, DngError> {
        let Some(values) = self.numbers(tag)? else {
            return Ok(None);
        };
        let count = values.len();
        let values = values.try_into();
        values
            .map(Some)
            .map_err(|_| broken(tag, &format!("has {count} numbers instead of {N}")))
    }

    pub fn number(&self, tag: u16) -> Result<Option<f64>, DngError> {
        Ok(self.array(tag)?.map(|[it]| it))
    }

    pub fn text(&self, tag: u16) -> Result<Option<String>, DngError> {
        let text = |it: &[u8]| {
            let text = String::from_utf8_lossy(it);
            text.trim_end_matches('\0').trim().to_owned()
        };
        Ok(self.bytes(tag)?.map(text))
    }
}

pub fn broken(tag: u16, message: &str) -> DngError {
    DngError::Broken(format!("tag {tag} {message}"))
}

/// Bytes of one value of a TIFF type.
fn size_of(kind: u16) -> Option<usize> {
    match kind {
        1 | 2 | 6 | 7 => Some(1),
        3 | 8 => Some(2),
        4 | 9 | 11 | 13 => Some(4),
        5 | 10 | 12 => Some(8),
        _ => None,
    }
}

/// An unsigned number of up to 8 bytes.
fn integer(bytes: &[u8], is_big_endian: bool) -> u64 {
    let add = |sum: u64, it: &u8| sum << 8 | u64::from(*it);
    if is_big_endian {
        bytes.iter().fold(0, add)
    } else {
        bytes.iter().rev().fold(0, add)
    }
}
