use camphore_devicepack::{ColorCalibration, Illuminant};
use camphore_profile::Mode;
use serde_json::{Value, json};

use super::*;

type Run = fn(Data, &Params) -> Result<Data, String>;

/// A stage for the tests. Its work is a function.
struct TestStage {
    id: &'static str,
    input: Kind,
    output: Kind,
    run: Run,
}

impl Stage for TestStage {
    fn id(&self) -> &'static str {
        self.id
    }

    fn input(&self) -> Kind {
        self.input
    }

    fn output(&self) -> Kind {
        self.output
    }

    fn halo(&self, _: &Params) -> Result<usize, String> {
        Ok(0)
    }

    fn run(&self, _: &StageContext, input: Data, params: &Params) -> Result<Data, String> {
        (self.run)(input, params)
    }
}

fn stage(id: &'static str, input: Kind, output: Kind, run: Run) -> Box<dyn Stage> {
    Box::new(TestStage {
        id,
        input,
        output,
        run,
    })
}

/// The mean of all frames.
fn merge() -> Box<dyn Stage> {
    stage(
        "merge",
        Kind::LinearBurst,
        Kind::LinearMosaic,
        |input, _| {
            let count = input.images.len() as f32;
            let mut mean = input.images[0].clone();
            for (i, sample) in mean.samples.iter_mut().enumerate() {
                *sample = input.images.iter().map(|it| it.samples[i]).sum::<f32>() / count;
            }
            Ok(Data {
                kind: Kind::LinearMosaic,
                images: vec![mean],
            })
        },
    )
}

/// Copies each sample into three channels.
fn demosaic() -> Box<dyn Stage> {
    stage(
        "demosaic",
        Kind::LinearMosaic,
        Kind::CameraRgb,
        |mut input, _| {
            let image = &mut input.images[0];
            image.samples = image.samples.iter().flat_map(|it| [*it; 3]).collect();
            input.kind = Kind::CameraRgb;
            Ok(input)
        },
    )
}

/// Adds the exposure bias to each sample.
fn tone() -> Box<dyn Stage> {
    stage(
        "tone",
        Kind::CameraRgb,
        Kind::CameraRgb,
        |mut input, params| {
            let bias: f32 = params.get("exposureBias")?;
            let samples = &mut input.images[0].samples;
            samples.iter_mut().for_each(|it| *it += bias);
            Ok(input)
        },
    )
}

fn registry() -> Registry {
    Registry::new(vec![merge(), demosaic(), tone()]).unwrap()
}

fn settings(stages: Value) -> Mode {
    serde_json::from_value(json!({ "pipeline": stages })).unwrap()
}

/// Two frames with two pixels each. Their mean is 0.25 and 0.5.
fn burst() -> Data {
    let frame = |samples: [f32; 2]| Image {
        width: 2,
        height: 1,
        samples: samples.into(),
    };
    Data {
        kind: Kind::LinearBurst,
        images: vec![frame([0.0, 0.25]), frame([0.5, 0.75])],
    }
}

/// From linear Rec.2020 to CIE XYZ with a D50 white point.
pub const REC2020_TO_XYZ: [[f64; 3]; 3] = [
    [0.6734802, 0.1656712, 0.1250486],
    [0.2790426, 0.6753445, 0.0456129],
    [-0.0019335, 0.0299828, 0.7968506],
];

/// A shot without defects, in white light, from a camera that sees the colors of the working space.
pub fn shot(frames: Vec<Frame>) -> Shot {
    let light = |temperature_k| Illuminant {
        temperature_k,
        forward_matrix: REC2020_TO_XYZ,
    };
    Shot {
        color_filter: ColorFilter::Rggb,
        defects: vec![],
        frames,
        white_balance: [1.0; 3],
        temperature_k: 5000.0,
        calibration: ColorCalibration {
            illuminants: [light(2500.0), light(6500.0)],
        },
    }
}

fn samples(data: &Data) -> &[f32] {
    &data.images[0].samples
}

#[test]
fn the_stages_run_in_order_with_the_settings_of_the_profile() {
    let registry = registry();
    let settings = settings(json!({ "tone": { "params": { "exposureBias": 1.0 } } }));
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    let render = pipeline.run(&shot(vec![]), burst(), &[]).unwrap();
    assert_eq!(render.result.kind, Kind::CameraRgb);
    assert_eq!(samples(&render.result), [1.25, 1.25, 1.25, 1.5, 1.5, 1.5]);
    let ids: Vec<_> = render.stages.iter().map(|it| it.id).collect();
    assert_eq!(ids, ["merge", "demosaic", "tone"]);
    assert!(render.stages.iter().all(|it| it.output.is_none()));
}

#[test]
fn a_parameter_that_is_not_set_has_its_default() {
    let registry = registry();
    let pipeline = Pipeline::build(&registry, &Mode::default()).unwrap();
    let render = pipeline.run(&shot(vec![]), burst(), &[]).unwrap();
    assert_eq!(samples(&render.result), [0.25, 0.25, 0.25, 0.5, 0.5, 0.5]);
}

#[test]
fn a_stage_that_is_switched_off_leaves_the_image_as_it_is() {
    let registry = registry();
    let settings =
        settings(json!({ "tone": { "enabled": false, "params": { "exposureBias": 1.0 } } }));
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    let render = pipeline
        .run(&shot(vec![]), burst(), &["demosaic", "tone"])
        .unwrap();
    assert_eq!(render.stages.len(), 2);
    assert_eq!(render.stages[1].output.as_ref(), Some(&render.result));
}

#[test]
fn a_stage_that_changes_the_kind_of_data_cannot_be_switched_off() {
    let denoise = stage("denoise", Kind::LinearMosaic, Kind::CameraRgb, |it, _| {
        Ok(it)
    });
    let registry = Registry::new(vec![merge(), denoise]).unwrap();
    let settings = settings(json!({ "denoise": { "enabled": false } }));
    let error = Pipeline::build(&registry, &settings).err().unwrap();
    assert_eq!(
        error.to_string(),
        "pipeline setup: denoise cannot be switched off"
    );
}

#[test]
fn captured_outputs_do_not_change_the_result() {
    let registry = registry();
    let settings = settings(json!({ "tone": { "params": { "exposureBias": 0.1 } } }));
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    let bits = |render: &Render| -> Vec<u32> {
        samples(&render.result)
            .iter()
            .map(|it| it.to_bits())
            .collect()
    };
    let plain = pipeline.run(&shot(vec![]), burst(), &[]).unwrap();
    let captured = pipeline
        .run(&shot(vec![]), burst(), &["merge", "tone"])
        .unwrap();
    assert_eq!(bits(&plain), bits(&captured));
    let outputs: Vec<_> = captured
        .stages
        .iter()
        .map(|it| it.output.as_ref())
        .collect();
    assert_eq!(samples(outputs[0].unwrap()), [0.25, 0.5]);
    assert_eq!(outputs[1], None);
    assert_eq!(outputs[2], Some(&captured.result));
}

#[test]
fn settings_for_a_stage_that_does_not_exist_are_listed() {
    let registry = registry();
    let settings = settings(json!({
        "tone": { "enabled": true },
        "denoise": { "enabled": true },
        "detail": { "enabled": false },
        "output": { "params": {} },
    }));
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    assert_eq!(pipeline.not_available(), ["denoise", "output"]);
    let nothing = Registry::new(vec![]).unwrap();
    let pipeline = Pipeline::build(&nothing, &Mode::default()).unwrap();
    assert!(pipeline.not_available().is_empty());
    assert_eq!(
        pipeline.run(&shot(vec![]), burst(), &[]).unwrap().result,
        burst()
    );
}

#[test]
fn stages_that_do_not_fit_together_are_refused() {
    let error = |stages| Registry::new(stages).err().unwrap().to_string();
    assert_eq!(
        error(vec![merge(), tone()]),
        "pipeline setup: merge gives LinearMosaic, but tone takes CameraRgb"
    );
    assert_eq!(
        error(vec![merge(), demosaic(), tone(), tone()]),
        "pipeline setup: two stages named tone"
    );
}

#[test]
fn an_error_names_its_stage() {
    let run = |run: Run| {
        let registry = Registry::new(vec![
            merge(),
            stage("denoise", Kind::LinearMosaic, Kind::LinearMosaic, run),
        ]);
        let registry = registry.unwrap();
        let pipeline = Pipeline::build(&registry, &Mode::default()).unwrap();
        let error = pipeline.run(&shot(vec![]), burst(), &[]).unwrap_err();
        assert_eq!(error.user_message(), "This photo could not be processed.");
        error.to_string()
    };
    assert_eq!(
        run(|_, _| Err("no memory".to_owned())),
        "stage denoise: no memory"
    );
    assert_eq!(
        run(|it, params| params.get::<f32>("lumaStrength").map(|_| it)),
        "stage denoise: lumaStrength is not set"
    );
    assert_eq!(
        run(|it, _| Ok(Data {
            kind: Kind::CameraRgb,
            ..it
        })),
        "stage denoise: CameraRgb instead of LinearMosaic"
    );
    assert_eq!(
        run(|it, _| Ok(Data {
            images: vec![],
            ..it
        })),
        "stage denoise: LinearMosaic with 0 images"
    );
    assert_eq!(
        run(|mut it, _| {
            it.images.push(it.images[0].clone());
            Ok(it)
        }),
        "stage denoise: LinearMosaic with 2 images"
    );
    assert_eq!(
        run(|mut it, _| {
            it.images[0].samples.pop();
            Ok(it)
        }),
        "stage denoise: LinearMosaic of 2x1 with 1 samples"
    );
}

#[test]
fn an_input_that_does_not_fit_is_refused() {
    let registry = registry();
    let pipeline = Pipeline::build(&registry, &Mode::default()).unwrap();
    let error = |input| {
        pipeline
            .run(&shot(vec![]), input, &[])
            .unwrap_err()
            .to_string()
    };
    let mosaic = Data {
        kind: Kind::LinearMosaic,
        ..burst()
    };
    assert_eq!(
        error(mosaic),
        "pipeline input: LinearMosaic instead of LinearBurst"
    );
    let mut mixed = burst();
    mixed.images[1].width = 1;
    mixed.images[1].samples.pop();
    assert_eq!(
        error(mixed),
        "pipeline input: LinearBurst with images of different sizes"
    );
    let mut broken = burst();
    broken.images.iter_mut().for_each(|it| it.height = 2);
    assert_eq!(
        error(broken),
        "pipeline input: LinearBurst of 2x2 with 2 samples"
    );
}

/// Two frames of a gray surface with a broken pixel. The camera sees red as 0.5, green as 0.75 and blue as 0.25.
#[test]
fn the_real_stages_turn_a_burst_into_one_image() {
    let registry = Registry::new(vec![
        Box::new(PreProcess),
        Box::new(MeanMerge),
        Box::new(BilinearDemosaic),
        Box::new(WhiteBalance),
        Box::new(GlobalTone),
    ]);
    let registry = registry.unwrap();
    let settings = settings(json!({
        "preProcess": {}, "merge": {}, "demosaic": {}, "whiteBalance": {}, "tone": {}
    }));
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    assert!(pipeline.not_available().is_empty());

    let frame = |black: f32, white: f32| Frame {
        black: [black; 4],
        white,
        shading: None,
        exposure: 1.0,
    };
    let shot = Shot {
        defects: vec![(2, 2)],
        white_balance: [1.5, 1.0, 3.0],
        ..shot(vec![frame(64.0, 1088.0), frame(0.0, 256.0)])
    };
    let image = |red: f32, green: f32, blue: f32| {
        let rows = [[red, green, red, green], [green, blue, green, blue]];
        let mut samples = [rows, rows].concat().concat();
        samples[10] = 0.0;
        Image {
            width: 4,
            height: 4,
            samples,
        }
    };
    let input = Data {
        kind: Kind::SensorBurst,
        images: vec![image(448.0, 960.0, 320.0), image(160.0, 160.0, 64.0)],
    };
    let render = pipeline.run(&shot, input, &["demosaic"]).unwrap();
    let camera = render.stages[2].output.as_ref().unwrap();
    assert_eq!(samples(camera), [[0.5, 0.75, 0.25]; 16].concat());
    assert_eq!(render.result.kind, Kind::WorkingRgb);
    let result = samples(&render.result);
    assert_eq!(result.len(), 16 * 3);
    assert!(result.iter().all(|it| (it - 0.75).abs() <= 1e-6));
}
