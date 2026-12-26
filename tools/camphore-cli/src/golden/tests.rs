use super::*;

fn case(i: usize, stages: Value) -> Case {
    let mut case = cases().into_iter().nth(i).unwrap();
    case.stages = stages;
    case
}

/// What is wrong if `new` takes the place of the render of `case`.
fn problems_of(case: &Case, new: &[u8]) -> Vec<String> {
    let stored = render(case).unwrap();
    compare_files(&stored, new, case.space).unwrap().1
}

#[test]
fn equal_input_gives_equal_files() {
    for case in cases() {
        assert!(render(&case).unwrap() == render(&case).unwrap());
    }
}

#[test]
fn another_rounding_is_accepted() {
    for case in cases() {
        let mut image = develop(&case).unwrap();
        for (i, sample) in image.images[0].samples.iter_mut().enumerate() {
            *sample *= if i % 5 < 2 { 1.0 + 1e-5 } else { 1.0 - 1e-5 };
        }
        let file = encode(&case, &image).unwrap();
        assert!(file != render(&case).unwrap(), "{}: no change", case.name);
        assert_eq!(problems_of(&case, &file), [""; 0], "{}", case.name);
    }
}

#[test]
fn a_small_change_of_a_stage_is_found() {
    let [neutral, toned] = cases();
    let brighter = case(
        0,
        json!({ "tone": { "params": { "exposureBias": 0.0001 } } }),
    );
    assert!(!problems_of(&neutral, &render(&brighter).unwrap()).is_empty());
    let mut stages = toned.stages.clone();
    stages["tone"]["params"]["shadowLift"] = json!(0.301);
    assert!(!problems_of(&toned, &render(&case(1, stages)).unwrap()).is_empty());
}

#[test]
fn a_single_broken_pixel_is_found() {
    let [neutral, _] = cases();
    let mut image = develop(&neutral).unwrap();
    image.images[0].samples[3 * 1000] += 0.2;
    let problems = problems_of(&neutral, &encode(&neutral, &image).unwrap());
    let expected = "the largest color difference ";
    assert!(
        problems.iter().any(|it| it.starts_with(expected)),
        "{problems:?}"
    );
}

#[test]
fn another_color_profile_is_found() {
    let [neutral, _] = cases();
    let mut other = case(0, json!({}));
    other.space = OutputSpace::Srgb;
    let problems = problems_of(&neutral, &render(&other).unwrap());
    let expected = "the color profile is not the same";
    assert!(problems.iter().any(|it| it == expected), "{problems:?}");
}

#[test]
fn files_that_cannot_be_compared_say_why() {
    let [neutral, _] = cases();
    let file = render(&neutral).unwrap();
    let mut small = develop(&neutral).unwrap();
    small.images[0].height = 48;
    small.images[0].samples.truncate(128 * 48 * 3);
    let small = encode(&neutral, &small).unwrap();
    let error = |stored: &[u8]| compare_files(stored, &file, neutral.space).unwrap_err();
    assert_eq!(error(&small), "the size is 128x96 instead of 128x48");
    assert!(error(b"not a photo").starts_with("the stored file is broken: "));
}
