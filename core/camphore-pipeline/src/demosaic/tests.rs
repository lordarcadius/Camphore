use crate::*;

/// The colors of each pixel, row by row.
fn demosaic(color_filter: ColorFilter, width: usize, samples: &[f32]) -> Result<Vec<f32>, String> {
    let shot = Shot {
        color_filter,
        defects: vec![],
        frames: vec![],
    };
    let input = Data {
        kind: Kind::LinearMosaic,
        images: vec![Image {
            width,
            height: samples.len() / width,
            samples: samples.into(),
        }],
    };
    let context = StageContext { shot: &shot };
    let mut output = BilinearDemosaic.run(&context, input, &Params::default())?;
    assert_eq!(output.kind, Kind::CameraRgb);
    Ok(output.images.remove(0).samples)
}

#[test]
fn a_flat_color_stays_flat_in_every_pattern() {
    let [r, g, b] = [0.25, 0.5, -0.125];
    let patterns = [
        (ColorFilter::Rggb, [[r, g, r, g, r], [g, b, g, b, g]]),
        (ColorFilter::Grbg, [[g, r, g, r, g], [b, g, b, g, b]]),
        (ColorFilter::Gbrg, [[g, b, g, b, g], [r, g, r, g, r]]),
        (ColorFilter::Bggr, [[b, g, b, g, b], [g, r, g, r, g]]),
    ];
    for (color_filter, [even, odd]) in patterns {
        let samples = [even, odd, even].concat();
        let expected = [[r, g, b]; 15].concat();
        assert_eq!(demosaic(color_filter, 5, &samples).unwrap(), expected);
    }
}

#[test]
fn missing_colors_are_the_mean_of_their_neighbors() {
    #[rustfmt::skip]
    let samples = [
         1.0,  2.0,  4.0,   8.0,
        16.0, 32.0, 64.0, 128.0,
         3.0,  5.0,  7.0,   9.0,
        10.0, 20.0, 30.0,  40.0,
    ];
    let rgb = demosaic(ColorFilter::Rggb, 4, &samples).unwrap();
    let pixel = |x: usize, y: usize| &rgb[(y * 4 + x) * 3..][..3];
    assert_eq!(pixel(2, 2), [7.0, 27.0, 55.0], "red");
    assert_eq!(pixel(1, 1), [3.75, 21.75, 32.0], "blue");
    assert_eq!(pixel(1, 2), [5.0, 5.0, 26.0], "green in a red row");
    assert_eq!(pixel(2, 1), [5.5, 64.0, 80.0], "green in a blue row");
    assert_eq!(pixel(0, 0), [1.0, 9.0, 32.0], "top left corner");
    assert_eq!(pixel(3, 0), [4.0, 8.0, 128.0], "top right corner");
    assert_eq!(pixel(3, 3), [7.0, 19.5, 40.0], "bottom right corner");
}

#[test]
fn values_below_black_and_above_white_stay() {
    let rgb = demosaic(ColorFilter::Rggb, 2, &[-0.5, 2.0, 3.0, 1.5]).unwrap();
    assert_eq!(rgb[..3], [-0.5, 2.5, 1.5]);
}

#[test]
fn an_image_without_all_colors_is_refused() {
    for width in [1, 4] {
        let error = demosaic(ColorFilter::Rggb, width, &[0.0; 4]).unwrap_err();
        let height = 4 / width;
        let message = format!("{width}x{height} pixels do not have all colors");
        assert_eq!(error, message);
    }
}
