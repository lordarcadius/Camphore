use camphore_profile::Mode;
use serde_json::json;

use crate::*;

/// Black is 0, white is 1, so that the samples keep their numbers.
fn frame() -> Frame {
    Frame {
        black: [0.0; 4],
        white: 1.0,
        shading: None,
        exposure: 1.0,
    }
}

fn shot(frames: Vec<Frame>) -> Shot {
    Shot {
        color_filter: ColorFilter::Rggb,
        defects: vec![],
        frames,
    }
}

fn image(width: usize, samples: &[f32]) -> Image {
    Image {
        width,
        height: samples.len() / width,
        samples: samples.into(),
    }
}

/// Runs the stage with the settings of a profile.
fn try_run(shot: &Shot, images: Vec<Image>, threshold: f64) -> Result<Vec<Image>, PipelineError> {
    let registry = Registry::new(vec![Box::new(PreProcess)]).unwrap();
    let settings = json!({
        "pipeline": { "preProcess": { "params": { "defectThreshold": threshold } } }
    });
    let settings: Mode = serde_json::from_value(settings).unwrap();
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    let kind = Kind::SensorBurst;
    let render = pipeline.run(shot, Data { kind, images }, &[])?;
    assert_eq!(render.result.kind, Kind::LinearBurst);
    Ok(render.result.images)
}

fn run(shot: &Shot, image: Image) -> Vec<f32> {
    let mut images = try_run(shot, vec![image], 1.0).unwrap();
    images.remove(0).samples
}

#[test]
fn each_place_of_the_pattern_has_its_own_black_level() {
    let shot = shot(vec![Frame {
        black: [0.0, 16.0, 32.0, 48.0],
        white: 64.0,
        ..frame()
    }]);
    #[rustfmt::skip]
    let sensor = image(4, &[
        32.0, 40.0, 64.0, 16.0,
        48.0, 56.0, 32.0, 64.0,
        16.0, 64.0,  0.0, 28.0,
    ]);
    #[rustfmt::skip]
    let expected = [
        0.5, 0.5, 1.0, 0.0,
        0.5, 0.5, 0.0, 1.0,
        0.25, 1.0, 0.0, 0.25,
    ];
    assert_eq!(run(&shot, sensor), expected);
}

#[test]
fn values_outside_black_and_white_are_not_cut_off() {
    let shot = shot(vec![Frame {
        black: [64.0; 4],
        white: 320.0,
        ..frame()
    }]);
    assert_eq!(run(&shot, image(2, &[0.0, 384.0])), [-0.25, 1.25]);
}

#[test]
fn each_color_gets_its_own_shading_gain() {
    let map = ShadingMap {
        columns: 1,
        rows: 1,
        gains: vec![[2.0, 3.0, 5.0, 7.0]],
    };
    let run = |color_filter| {
        let frame = Frame {
            shading: Some(map.clone()),
            ..frame()
        };
        let shot = Shot {
            color_filter,
            ..shot(vec![frame])
        };
        run(&shot, image(2, &[1.0; 6]))
    };
    assert_eq!(run(ColorFilter::Rggb), [2.0, 3.0, 5.0, 7.0, 2.0, 3.0]);
    assert_eq!(run(ColorFilter::Grbg), [3.0, 2.0, 7.0, 5.0, 3.0, 2.0]);
    assert_eq!(run(ColorFilter::Gbrg), [3.0, 7.0, 2.0, 5.0, 3.0, 7.0]);
    assert_eq!(run(ColorFilter::Bggr), [7.0, 3.0, 5.0, 2.0, 7.0, 3.0]);
}

#[test]
fn the_shading_map_reaches_from_corner_to_corner() {
    let gains = [1.0, 2.0, 6.0, 3.0, 4.0, 8.0].map(|it| [it; 4]);
    let shot = shot(vec![Frame {
        shading: Some(ShadingMap {
            columns: 3,
            rows: 2,
            gains: gains.into(),
        }),
        ..frame()
    }]);
    #[rustfmt::skip]
    let expected = [
        1.0, 1.5, 2.0, 4.0, 6.0,
        2.0, 2.5, 3.0, 5.0, 7.0,
        3.0, 3.5, 4.0, 6.0, 8.0,
    ];
    assert_eq!(run(&shot, image(5, &[1.0; 15])), expected);
    assert_eq!(run(&shot, image(1, &[1.0])), [1.0]);
}

#[test]
fn listed_defects_get_the_median_of_their_good_neighbors() {
    #[rustfmt::skip]
    let sensor = image(5, &[
        0.1, 0.0, 0.2, 0.0, 0.3,
        0.0, 0.0, 0.0, 0.0, 0.0,
        0.4, 0.0, 0.9, 0.0, 0.5,
        0.0, 0.0, 0.0, 0.0, 0.0,
        0.6, 0.0, 0.7, 0.0, 0.8,
    ]);
    let run = |defects: &[(usize, usize)]| {
        let shot = Shot {
            defects: defects.into(),
            ..shot(vec![frame()])
        };
        run(&shot, sensor.clone())
    };
    let changed = |defects, at: usize, value: f32| {
        let mut expected = sensor.samples.clone();
        expected[at] = value;
        assert_eq!(run(defects), expected);
    };
    changed(&[(2, 2)], 12, (0.4 + 0.5) / 2.0);
    changed(&[(2, 2), (2, 2)], 12, (0.4 + 0.5) / 2.0);
    changed(&[(0, 0)], 0, 0.4);
    let two = run(&[(2, 2), (4, 2)]);
    assert_eq!((two[12], two[14]), (0.4, (0.3 + 0.7) / 2.0));
}

#[test]
fn a_defect_without_a_good_neighbor_stays_as_it_is() {
    let shot = Shot {
        defects: vec![(0, 0), (2, 0)],
        ..shot(vec![frame()])
    };
    let sensor = image(3, &[0.5, 0.25, 1.0]);
    assert_eq!(run(&shot, sensor.clone()), sensor.samples);
}

#[test]
fn the_search_finds_pixels_that_stand_out_from_all_neighbors() {
    let sensor = |center: f32| {
        #[rustfmt::skip]
        let samples = [
            0.25, 0.0, 0.25, 0.0, 0.25,
            0.0,  0.0, 0.0,  0.0, 0.0,
            0.25, 0.0, center, 0.0, 0.5,
            0.0,  0.0, 0.0,  0.0, 0.0,
            0.5,  0.0, 0.5,  0.0, 0.5,
        ];
        image(5, &samples)
    };
    let expect = |center, threshold, expected| {
        let images = try_run(&shot(vec![frame()]), vec![sensor(center)], threshold).unwrap();
        assert_eq!(images[0], sensor(expected), "{center} {threshold}");
    };
    expect(0.75, 0.25, 0.75);
    expect(0.75, 0.125, 0.375);
    expect(0.0, 0.25, 0.0);
    expect(0.0, 0.125, 0.375);
    expect(0.375, 0.0, 0.375);
}

#[test]
fn a_threshold_of_1_does_not_search() {
    let shot = shot(vec![Frame {
        black: [64.0; 4],
        white: 320.0,
        ..frame()
    }]);
    let mut sensor = image(5, &[0.0; 25]);
    sensor.samples[12] = 320.0;
    let mut expected = [-0.25; 25];
    expected[12] = 1.0;
    assert_eq!(run(&shot, sensor), expected);
}

#[test]
fn bright_corners_from_the_shading_map_are_not_defects() {
    let shot = shot(vec![Frame {
        shading: Some(ShadingMap {
            columns: 2,
            rows: 1,
            gains: vec![[1.0; 4], [5.0; 4]],
        }),
        ..frame()
    }]);
    let images = try_run(&shot, vec![image(5, &[0.25; 5])], 0.125).unwrap();
    assert_eq!(images[0].samples, [0.25, 0.5, 0.75, 1.0, 1.25]);
}

#[test]
fn a_listed_defect_does_not_hide_another_one_from_the_search() {
    let shot = Shot {
        defects: vec![(0, 0)],
        ..shot(vec![frame()])
    };
    let sensor = image(7, &[1.0, 0.0, 0.75, 0.0, 0.25, 0.0, 0.25]);
    let images = try_run(&shot, vec![sensor], 0.25).unwrap();
    assert_eq!(images[0].samples, [1.0, 0.0, 0.25, 0.0, 0.25, 0.0, 0.25]);
}

#[test]
fn a_pixel_depends_on_nothing_outside_the_halo() {
    const SIZE: usize = 24;
    let halo = PreProcess.halo(&Params::default()).unwrap();
    let samples: Vec<f32> = (0..SIZE * SIZE)
        .map(|i| (i * i * 31 % 257) as f32 / 256.0)
        .collect();
    let search = |image| {
        let images = try_run(&shot(vec![frame()]), vec![image], 0.125).unwrap();
        images[0].samples.clone()
    };
    let whole = search(image(SIZE, &samples));
    let side = 2 * halo + 1;
    for top in 0..=SIZE - side {
        for left in 0..=SIZE - side {
            let rows = (top..top + side).map(|y| y * SIZE + left);
            let tile: Vec<f32> = rows.flat_map(|i| &samples[i..i + side]).copied().collect();
            let center = search(image(side, &tile))[halo * side + halo];
            assert_eq!(center, whole[(top + halo) * SIZE + left + halo]);
        }
    }
}

#[test]
fn frames_with_different_levels_and_exposure_become_equal() {
    let shading = |gain| {
        Some(ShadingMap {
            columns: 1,
            rows: 1,
            gains: vec![[gain; 4]],
        })
    };
    let long = Frame {
        black: [64.0; 4],
        white: 1088.0,
        shading: shading(2.0),
        exposure: 4.0,
    };
    let short = Frame {
        black: [32.0; 4],
        white: 544.0,
        shading: shading(1.0),
        exposure: 0.5,
    };
    let images = vec![image(2, &[320.0, 1088.0]), image(2, &[64.0, 160.0])];
    let result = try_run(&shot(vec![long, short]), images, 1.0).unwrap();
    assert_eq!(result[0].samples, [0.5, 2.0]);
    assert_eq!(result[1].samples, [0.5, 2.0]);
}

#[test]
fn shot_data_that_does_not_fit_is_refused() {
    let error = |shot: &Shot| {
        let images = vec![image(2, &[0.0; 4])];
        let error = try_run(shot, images, 1.0).unwrap_err().to_string();
        error.strip_prefix("stage preProcess: ").unwrap().to_owned()
    };
    let frame_error = |frame| {
        let error = error(&shot(vec![frame]));
        error.strip_prefix("frame 0: ").unwrap().to_owned()
    };
    let map = |columns, rows, gains| {
        frame_error(Frame {
            shading: Some(ShadingMap {
                columns,
                rows,
                gains,
            }),
            ..frame()
        })
    };
    assert_eq!(
        error(&shot(vec![frame(), frame()])),
        "1 images with the data of 2 frames"
    );
    for (black, white) in [(1.0, 1.0), (f32::NAN, 1.0), (0.0, f32::INFINITY)] {
        let black = [0.0, 0.0, 0.0, black];
        let message = format!("black level {black:?} with white level {white}");
        assert_eq!(
            frame_error(Frame {
                black,
                white,
                ..frame()
            }),
            message
        );
    }
    for exposure in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let message = format!("exposure {exposure}");
        assert_eq!(
            frame_error(Frame {
                exposure,
                ..frame()
            }),
            message
        );
    }
    assert_eq!(
        map(2, 2, vec![[1.0; 4]; 3]),
        "shading map of 2x2 with 3 points"
    );
    assert_eq!(map(0, 0, vec![]), "shading map of 0x0 with 0 points");
    assert_eq!(
        map(1, 1, vec![[1.0, 1.0, 0.0, 1.0]]),
        "shading map with a gain that is not positive"
    );
    for defect in [(2, 0), (0, 2)] {
        let shot = Shot {
            defects: vec![(1, 1), defect],
            ..shot(vec![frame()])
        };
        let (x, y) = defect;
        assert_eq!(
            error(&shot),
            format!("defect at {x}, {y} is outside the image")
        );
    }
}
