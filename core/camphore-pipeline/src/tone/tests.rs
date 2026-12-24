use camphore_profile::Mode;
use serde_json::{Value, json};

use crate::tests::shot;
use crate::*;

/// Runs the stage with the settings of a profile.
fn run(tone: Value, samples: &[f32]) -> Vec<f32> {
    let registry = Registry::new(vec![Box::new(GlobalTone)]).unwrap();
    let settings: Mode = serde_json::from_value(json!({ "pipeline": { "tone": tone } })).unwrap();
    let pipeline = Pipeline::build(&registry, &settings).unwrap();
    let input = Data {
        kind: Kind::WorkingRgb,
        images: vec![Image {
            width: samples.len() / 3,
            height: 1,
            samples: samples.into(),
        }],
    };
    let mut render = pipeline.run(&shot(vec![]), input, &[]).unwrap();
    render.result.images.remove(0).samples
}

fn with(exposure_bias: f64, shadow_lift: f64, highlight_rolloff: f64) -> Value {
    json!({ "params": {
        "exposureBias": exposure_bias,
        "shadowLift": shadow_lift,
        "highlightRolloff": highlight_rolloff,
    } })
}

fn gray(tone: Value, value: f32) -> f32 {
    let [r, g, b] = run(tone, &[value; 3])[..] else {
        panic!("not one pixel");
    };
    assert!(r == g && g == b);
    r
}

#[test]
fn the_defaults_and_a_stage_that_is_off_change_nothing() {
    #[rustfmt::skip]
    let samples = [
        0.1, 0.7, 1.0,
        0.0, 0.0, 0.0,
        -0.3, 0.01, 0.2,
        -0.1, -0.2, 0.0,
        1.5, 0.5, -0.2,
    ];
    let bits = |it: &[f32]| it.iter().map(|it| it.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&run(json!({}), &samples)), bits(&samples));
    let mut off = with(2.0, 1.0, 1.0);
    off["enabled"] = json!(false);
    assert_eq!(bits(&run(off, &samples)), bits(&samples));
}

#[test]
fn the_exposure_bias_counts_in_ev() {
    let dark = [0.25, 0.125, -0.0625];
    assert_eq!(run(with(1.0, 0.0, 0.0), &dark), [0.5, 0.25, -0.125]);
    let below_black = [-0.25, -0.5, 0.0];
    assert_eq!(run(with(1.0, 0.0, 0.0), &below_black), [-0.5, -1.0, 0.0]);
    assert_eq!(
        run(with(-2.0, 0.0, 0.0), &dark),
        [0.0625, 0.03125, -0.015625]
    );
}

#[test]
fn a_pixel_that_gets_too_bright_keeps_the_ratio_of_its_colors() {
    let orange = [1.0, 0.5, 0.25];
    assert_eq!(run(with(1.0, 0.0, 0.0), &orange), orange);
    let toned = run(with(2.0, 0.5, 0.75), &[0.5, 0.25, 0.125]);
    assert!(toned[0] < 1.0);
    assert_eq!((toned[1], toned[2]), (toned[0] / 2.0, toned[0] / 4.0));
}

#[test]
fn a_color_above_1_does_not_get_darker_or_brighter() {
    let saturated = [2.5, 0.5, -0.25];
    for exposure_bias in [0.0, 0.5, 1.0] {
        for highlight_rolloff in [0.0, 1.0] {
            let settings = with(exposure_bias, 1.0, highlight_rolloff);
            assert_eq!(run(settings, &saturated), saturated);
        }
    }
    let darker = run(with(-1.0, 0.0, 1.0), &saturated);
    assert_eq!(darker, [1.25, 0.25, -0.125]);
}

#[test]
fn the_rolloff_starts_at_the_knee_and_ends_at_white() {
    let soft = |value| gray(with(1.0, 0.0, 1.0), value);
    assert_eq!(soft(0.125), 0.25);
    assert_eq!(soft(0.25), 0.5);
    assert!((soft(0.5) - 7.0 / 9.0).abs() < 1e-6);
    assert_eq!(soft(1.0), 1.0);
    let hard = |value| gray(with(1.0, 0.0, 0.0), value);
    assert_eq!((hard(0.375), hard(0.5), hard(0.75)), (0.75, 1.0, 1.0));
}

#[test]
fn the_rolloff_changes_nothing_without_a_raised_exposure() {
    for exposure_bias in [0.0, -0.5] {
        for value in [0.6, 0.75, 0.9, 1.0] {
            let [soft, hard] = [1.0, 0.0].map(|it| gray(with(exposure_bias, 0.0, it), value));
            assert!(
                (soft - hard).abs() < 1e-6,
                "{exposure_bias} {value}: {soft}"
            );
        }
    }
}

#[test]
fn the_lift_is_strongest_in_the_deepest_shadows() {
    let lifted = |strength, value| gray(with(0.0, strength, 0.0), value);
    assert_eq!(lifted(1.0, 0.5), 0.505_859_4);
    assert_eq!(lifted(0.5, 0.5), 0.502_929_7);
    assert_eq!(lifted(1.0, 1.0), 1.0);
    let below_black = [-0.25, -0.5, -0.125];
    let result = run(with(0.0, 1.0, 0.0), &below_black);
    assert_eq!(result, [-1.0, -2.0, -0.5]);
}

#[test]
fn a_brighter_gray_never_becomes_darker_than_another_one() {
    const ROUNDING: f32 = 1e-6;
    let ramp: Vec<f32> = (0..=4000).flat_map(|i| [i as f32 / 2000.0; 3]).collect();
    for exposure_bias in [-3.0, 0.0, 0.01, 3.0] {
        for shadow_lift in [0.0, 1.0] {
            for highlight_rolloff in [0.0, 0.001, 1.0] {
                let settings = with(exposure_bias, shadow_lift, highlight_rolloff);
                let result = run(settings.clone(), &ramp);
                let goes_up = result.windows(4).all(|it| it[0] <= it[3] + ROUNDING);
                assert!(goes_up, "{settings}");
                let limit = |it: f32| it.max(1.0) + ROUNDING;
                let is_limited = result.iter().zip(&ramp).all(|(a, b)| *a <= limit(*b));
                assert!(is_limited, "{settings}");
            }
        }
    }
}
