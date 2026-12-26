//! Reads files that are made here, with the tags that Android writes.

use camphore_dng::{Dng, DngError, burst};
use camphore_pipeline::{ColorFilter, Kind};

const BYTE: u16 = 1;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;
const SIGNED_RATIONAL: u16 = 10;

const WIDTH: usize = 6;
const HEIGHT: usize = 4;

#[derive(Clone)]
struct Tag(u16, u16, Vec<i64>);

/// A small file. The value of a pixel is 100 times its row plus its column, plus 200.
#[derive(Clone)]
struct File {
    is_big_endian: bool,
    main: Vec<Tag>,
    /// Goes to a directory of its own if it is not empty.
    raw: Vec<Tag>,
    opcodes: Vec<u8>,
}

impl File {
    fn new() -> Self {
        let matrix = |factor: i64| (0..9).map(move |i| if i % 4 == 0 { factor } else { 0 });
        let main = vec![
            Tag(254, LONG, vec![0]),
            Tag(256, LONG, vec![WIDTH as i64]),
            Tag(257, LONG, vec![HEIGHT as i64]),
            Tag(258, SHORT, vec![16]),
            Tag(259, SHORT, vec![1]),
            Tag(262, SHORT, vec![32803]),
            Tag(277, SHORT, vec![1]),
            Tag(278, LONG, vec![1]),
            Tag(33421, SHORT, vec![2, 2]),
            Tag(33422, BYTE, vec![0, 1, 1, 2]),
            Tag(33434, RATIONAL, vec![20]),
            Tag(34855, SHORT, vec![100]),
            Tag(50706, BYTE, vec![1, 4, 0, 0]),
            Tag(50713, SHORT, vec![2, 2]),
            Tag(50714, RATIONAL, vec![6400, 6500, 6600, 6700]),
            Tag(50717, LONG, vec![1023]),
            Tag(50721, SIGNED_RATIONAL, matrix(100).collect()),
            Tag(50722, SIGNED_RATIONAL, matrix(100).collect()),
            Tag(50728, RATIONAL, vec![50, 100, 40]),
            Tag(50778, SHORT, vec![21]),
            Tag(50779, SHORT, vec![17]),
            Tag(50829, LONG, vec![0, 0, HEIGHT as i64, WIDTH as i64]),
            Tag(50964, SIGNED_RATIONAL, matrix(80).collect()),
            Tag(50965, SIGNED_RATIONAL, matrix(90).collect()),
        ];
        Self {
            is_big_endian: false,
            main,
            raw: Vec::new(),
            opcodes: Vec::new(),
        }
    }

    fn set(mut self, tag: u16, values: &[i64]) -> Self {
        let place = self.main.iter_mut().find(|it| it.0 == tag);
        place.expect("a tag of the file").2 = values.to_vec();
        self
    }

    fn without(mut self, tag: u16) -> Self {
        self.main.retain(|it| it.0 != tag);
        self
    }

    fn integer(&self, value: i64, size: usize) -> Vec<u8> {
        let bytes = value.to_le_bytes();
        let mut bytes = bytes[..size].to_vec();
        if self.is_big_endian {
            bytes.reverse();
        }
        bytes
    }

    /// Fractions are stored as hundredths.
    fn data(&self, Tag(_, kind, values): &Tag) -> (usize, Vec<u8>) {
        let bytes = values.iter().flat_map(|it| match *kind {
            BYTE => self.integer(*it, 1),
            SHORT => self.integer(*it, 2),
            LONG => self.integer(*it, 4),
            _ => [self.integer(*it, 4), self.integer(100, 4)].concat(),
        });
        (values.len(), bytes.collect())
    }

    fn add_directory(&self, file: &mut Vec<u8>, tags: &[Tag], opcodes: &[u8]) -> i64 {
        let mut entries = Vec::new();
        let mut all: Vec<_> = tags.iter().map(|it| (it.0, it.1, self.data(it))).collect();
        if !opcodes.is_empty() {
            all.push((51009, 7, (opcodes.len(), opcodes.to_vec())));
        }
        all.sort_by_key(|it| it.0);
        for (tag, kind, (count, mut data)) in all {
            if data.len() > 4 {
                let offset = file.len() as i64;
                file.extend(data);
                data = self.integer(offset, 4);
            }
            data.resize(4, 0);
            entries.extend(self.integer(i64::from(tag), 2));
            entries.extend(self.integer(i64::from(kind), 2));
            entries.extend(self.integer(count as i64, 4));
            entries.extend(data);
        }
        let offset = file.len() as i64;
        file.extend(self.integer(entries.len() as i64 / 12, 2));
        file.extend(entries);
        file.extend([0; 4]);
        offset
    }

    fn bytes(&self) -> Vec<u8> {
        let mut file = if self.is_big_endian { b"MM" } else { b"II" }.to_vec();
        file.extend(self.integer(42, 2));
        file.extend([0; 4]);
        let mut offsets = Vec::new();
        for y in 0..HEIGHT {
            offsets.push(file.len() as i64);
            for x in 0..WIDTH {
                file.extend(self.integer((200 + 100 * y + x) as i64, 2));
            }
        }
        let strips = [
            Tag(273, LONG, offsets),
            Tag(279, LONG, vec![WIDTH as i64 * 2; HEIGHT]),
        ];
        let mut main = self.main.clone();
        let mut opcodes = &self.opcodes[..];
        if self.raw.is_empty() {
            main.extend(strips);
        } else {
            let raw = [&self.raw[..], &strips].concat();
            let offset = self.add_directory(&mut file, &raw, opcodes);
            main.push(Tag(330, LONG, vec![offset]));
            opcodes = &[];
        }
        let first = self.add_directory(&mut file, &main, opcodes);
        file[4..8].copy_from_slice(&self.integer(first, 4));
        file
    }

    fn read(&self) -> Result<Dng, DngError> {
        Dng::read(&self.bytes())
    }
}

/// Four gain maps of 2x2 points. The gains of a map are its number plus the number of the point, in tenths.
/// `end` is what the maps give as the last row and column, counted from the size of the image.
fn gain_maps(end: usize) -> Vec<u8> {
    let mut list = 4u32.to_be_bytes().to_vec();
    for (i, [top, left]) in [[0, 0], [0, 1], [1, 0], [1, 1]].into_iter().enumerate() {
        let (bottom, right) = ((HEIGHT - end) as u32, (WIDTH - end) as u32);
        let mut data = Vec::new();
        for it in [top, left, bottom, right, 0, 1, 2, 2, 2, 2] {
            data.extend(it.to_be_bytes());
        }
        for it in [1.0f64, 1.0, 0.0, 0.0] {
            data.extend(it.to_be_bytes());
        }
        data.extend(1u32.to_be_bytes());
        for point in 0..4 {
            data.extend((1.0 + i as f32 + point as f32 / 10.0).to_be_bytes());
        }
        for it in [9, 0x0103_0000, 1, data.len() as u32] {
            list.extend(it.to_be_bytes());
        }
        list.extend(data);
    }
    list
}

#[test]
fn reads_both_byte_orders() {
    let little = File::new();
    let big = File {
        is_big_endian: true,
        ..little.clone()
    };
    let photo = little.read().unwrap();
    assert_eq!(photo, big.read().unwrap());

    assert_eq!((photo.image.width, photo.image.height), (WIDTH, HEIGHT));
    assert_eq!(photo.image.samples[..3], [200.0, 201.0, 202.0]);
    assert_eq!(photo.image.samples.last(), Some(&505.0));
    assert_eq!(photo.color_filter, ColorFilter::Rggb);
    assert_eq!(photo.frame.black, [64.0, 65.0, 66.0, 67.0]);
    assert_eq!(photo.frame.white, 1023.0);
    assert_eq!(photo.frame.exposure, 20.0);
    assert_eq!(photo.white_balance, [2.0, 1.0, 2.5]);
    assert_eq!(photo.left_out, [""; 0]);
}

#[test]
fn puts_the_warmer_light_first() {
    let lights = File::new().read().unwrap().calibration.illuminants;
    let found = lights.map(|it| (it.temperature_k, it.forward_matrix[0][0]));
    assert_eq!(found, [(2856.0, 0.9), (6504.0, 0.8)]);
}

#[test]
fn cuts_out_the_active_area() {
    let photo = File::new().set(50829, &[1, 2, 3, 6]).read().unwrap();
    assert_eq!((photo.image.width, photo.image.height), (4, 2));
    let expected = [302.0, 303.0, 304.0, 305.0, 402.0, 403.0, 404.0, 405.0];
    assert_eq!(photo.image.samples, expected);
    // The pattern starts at the active area, not at the image.
    assert_eq!(photo.color_filter, ColorFilter::Rggb);
}

#[test]
fn sorts_the_gains_by_color() {
    for end in [0, 1] {
        let mut file = File::new();
        file.opcodes = gain_maps(end);
        let map = file.read().unwrap().frame.shading.unwrap();
        assert_eq!((map.columns, map.rows), (2, 2));
        assert_eq!(map.gains[0], [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(map.gains[3], [1.3, 2.3, 3.3, 4.3]);

        let map = file.set(33422, &[2, 1, 1, 0]).read().unwrap().frame.shading;
        assert_eq!(map.unwrap().gains[0], [4.0, 2.0, 3.0, 1.0]);
    }
}

#[test]
fn finds_the_raw_image_behind_a_preview() {
    let mut file = File::new();
    let of_image =
        |it: &Tag| (254..=33422).contains(&it.0) || [50713, 50714, 50717, 50829].contains(&it.0);
    (file.raw, file.main) = file.main.into_iter().partition(of_image);
    file.main.push(Tag(254, LONG, vec![1]));
    file.main.push(Tag(262, SHORT, vec![6]));
    assert_eq!(file.read(), File::new().read());
}

#[test]
fn says_what_it_leaves_out() {
    let mut file = File::new();
    file.main.push(Tag(274, SHORT, vec![6]));
    file.main.push(Tag(50730, SIGNED_RATIONAL, vec![58]));
    let left_out = file.read().unwrap().left_out;
    assert_eq!(left_out.len(), 2, "{left_out:?}");
    assert!(left_out[1].contains("+0.58 EV"), "{left_out:?}");
}

#[test]
fn refuses_what_it_does_not_know() {
    let cases = [
        File::new().set(259, &[7]),
        File::new().set(258, &[12]),
        File::new().set(262, &[34892]),
        File::new().set(33422, &[0, 1, 2, 1]),
        File::new().without(50964),
    ];
    for (i, file) in cases.iter().enumerate() {
        let result = file.read();
        assert!(
            matches!(result, Err(DngError::NotSupported(_))),
            "{i}: {result:?}"
        );
    }
    let no_dng = File::new().without(50706).read();
    assert!(matches!(no_dng, Err(DngError::NotADng(_))));
    assert!(matches!(
        Dng::read(b"\xff\xd8\xff"),
        Err(DngError::NotADng(_))
    ));
}

#[test]
fn a_damaged_file_never_panics() {
    let mut file = File::new();
    file.opcodes = gain_maps(0);
    let bytes = file.bytes();
    for size in 0..bytes.len() {
        let _ = Dng::read(&bytes[..size]);
    }
    for i in 0..bytes.len() {
        for value in [0, 1, 0x7f, 0xff] {
            let mut damaged = bytes.clone();
            damaged[i] = value;
            let _ = Dng::read(&damaged);
        }
    }
}

#[test]
fn a_burst_needs_photos_that_fit_together() {
    let photo = |file: File| file.read().unwrap();
    let longer = File::new().set(33434, &[40]);
    let (shot, data) = burst(vec![photo(File::new()), photo(longer)]).unwrap();
    assert_eq!(data.kind, Kind::SensorBurst);
    let exposures: Vec<f32> = shot.frames.iter().map(|it| it.exposure).collect();
    assert_eq!(exposures, [20.0, 40.0]);

    let smaller = File::new().set(50829, &[0, 0, 2, 2]);
    let mixed = burst(vec![photo(File::new()), photo(smaller)]);
    assert!(matches!(mixed, Err(DngError::Burst(_))));
    assert!(matches!(burst(Vec::new()), Err(DngError::Burst(_))));
}
