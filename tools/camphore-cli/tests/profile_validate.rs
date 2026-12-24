mod common;

use std::fs;
use std::path::Path;

use common::run;
use serde_json::{Value, json};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../core/camphore-profile/tests/data/natural-detail.json"
);

/// Writes a profile file. Each test needs its own `name`.
fn file(name: &str, text: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn a_valid_profile_exits_with_0_and_says_what_was_not_checked() {
    let text = "not checked, no format yet: modes.photo.pipeline.denoise.params\n\
                not checked, no format yet: modes.photo.pipeline.detail.params\n\
                natural-detail.json: valid\n";
    assert_eq!(run(&["profile", "validate", EXAMPLE]), (0, text.to_owned()));
}

#[test]
fn a_problem_is_printed_and_exits_with_1() {
    let profile = file(
        "problem.json",
        r#"{ "schema": "camphore.profile/1", "id": "x", "name": "X", "modes": {}, "colour": 1 }"#,
    );
    let text =
        "error: problem.json: invalid profile: unknown keys: colour\nproblem.json: not valid\n";
    assert_eq!(
        run(&["profile", "validate", &profile]),
        (1, text.to_owned())
    );
}

#[test]
fn json_output_has_every_list() {
    let profile = file(
        "warning.json",
        r#"{ "schema": "camphore.profile/1", "id": "x", "name": "X", "modes": { "night": { "look": { "intensity": 2 } } } }"#,
    );
    let (code, text) = run(&["profile", "validate", "--json", &profile]);
    let warning = json!({ "file": "warning.json", "message": "modes.night.look.intensity changed from 2 to 1" });
    assert_eq!(code, 0);
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        json!({ "valid": true, "problems": [], "warnings": [warning], "notChecked": [] })
    );
}

#[test]
fn a_command_that_cannot_run_exits_with_2() {
    for arguments in [
        &["profile"][..],
        &["profile", "validate"],
        &["profile", "diff", EXAMPLE],
        &["profile", "validate", "--fast", EXAMPLE],
        &["profile", "validate", "no-such-file.json"],
        &["profile", "validate", env!("CARGO_TARGET_TMPDIR")],
    ] {
        assert_eq!(run(arguments).0, 2, "{arguments:?}");
    }
}
