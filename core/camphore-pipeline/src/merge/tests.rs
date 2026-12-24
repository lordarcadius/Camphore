use crate::*;

fn merge(frames: &[(f32, [f32; 2])]) -> Result<Data, String> {
    let shot = Shot {
        color_filter: ColorFilter::Rggb,
        defects: vec![],
        frames: frames
            .iter()
            .map(|(exposure, _)| frame(*exposure))
            .collect(),
    };
    run(&shot, frames.iter().map(|(_, samples)| *samples).collect())
}

fn frame(exposure: f32) -> Frame {
    Frame {
        black: [0.0; 4],
        white: 1.0,
        shading: None,
        exposure,
    }
}

fn run(shot: &Shot, frames: Vec<[f32; 2]>) -> Result<Data, String> {
    let images = frames.into_iter().map(|samples| Image {
        width: 2,
        height: 1,
        samples: samples.into(),
    });
    let input = Data {
        kind: Kind::LinearBurst,
        images: images.collect(),
    };
    MeanMerge.run(&StageContext { shot }, input, &Params::default())
}

fn samples(frames: &[(f32, [f32; 2])]) -> Vec<f32> {
    let mut data = merge(frames).unwrap();
    assert_eq!((data.kind, data.images.len()), (Kind::LinearMosaic, 1));
    data.images.remove(0).samples
}

#[test]
fn equal_frames_become_their_mean() {
    let frames = [(2.0, [0.5, -0.25]), (2.0, [0.25, 0.0]), (2.0, [0.75, 1.0])];
    assert_eq!(samples(&frames), [0.5, 0.25]);
}

#[test]
fn frames_with_another_exposure_are_left_out() {
    let clipped = (4.0, [0.5, 0.5]);
    let dark = (1.0, [0.875, 0.0]);
    let frames = [(2.0, [0.75, 0.25]), clipped, (2.0, [1.0, 0.5]), dark];
    assert_eq!(samples(&frames), [0.875, 0.375]);
}

#[test]
fn one_frame_stays_as_it_is() {
    let bits = |it: &[f32]| it.iter().map(|it| it.to_bits()).collect::<Vec<_>>();
    let frame = [0.1, -1.0 / 3.0];
    assert_eq!(bits(&samples(&[(2.0, frame)])), bits(&frame));
}

#[test]
fn a_shot_with_another_number_of_frames_is_refused() {
    let shot = Shot {
        color_filter: ColorFilter::Rggb,
        defects: vec![],
        frames: vec![frame(1.0)],
    };
    assert_eq!(
        run(&shot, vec![[0.0; 2]; 2]).unwrap_err(),
        "2 images with the data of 1 frames"
    );
}
