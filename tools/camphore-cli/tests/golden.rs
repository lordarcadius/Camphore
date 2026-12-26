mod common;

use std::fs;
use std::path::Path;

use common::run;
use serde_json::{Value, json};

const STORED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/golden");

/// A folder with new renders. Each test needs its own `name`.
fn folder(name: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let path = path.to_str().unwrap().to_owned();
    assert_eq!(run(&["golden", "update", &path]).0, 0);
    path
}

/// If this fails, the pipeline gives another photo than before. See testdata/README.md.
#[test]
fn the_renders_are_like_the_stored_files() {
    let (code, text) = run(&["golden", "check", STORED]);
    assert_eq!(code, 0, "{text}");
}

#[test]
fn new_files_are_equal_to_the_next_render() {
    let text = "ok invented-neutral: equal\nok invented-toned: equal\n";
    let folder = folder("golden-equal");
    assert_eq!(run(&["golden", "check", &folder]), (0, text.to_owned()));
    let (code, text) = run(&["golden", "check", "--json", &folder]);
    let result: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((code, &result["valid"]), (0, &json!(true)));
    let difference = &result["cases"][0]["difference"];
    assert_eq!(difference["psnr"], Value::Null);
    assert_eq!(difference["maxColorDifference"], json!(0.0));
}

#[test]
fn a_wrong_or_missing_file_exits_with_1() {
    let folder = folder("golden-wrong");
    let file = |name: &str| format!("{folder}/{name}.jpg");
    fs::copy(file("invented-toned"), file("invented-neutral")).unwrap();
    fs::remove_file(file("invented-toned")).unwrap();
    let (code, text) = run(&["golden", "check", &folder]);
    assert_eq!(code, 1);
    assert!(text.starts_with("FAILED invented-neutral: PSNR "), "{text}");
    let missing = "FAILED invented-toned\n  there is no stored file\n";
    assert!(text.ends_with(missing), "{text}");
}

#[test]
fn a_command_that_cannot_run_exits_with_2() {
    for arguments in [
        &["golden"][..],
        &["golden", "render"],
        &["golden", "check", "no-such-folder"],
        &["golden", "check", STORED, STORED],
        &["golden", "update", "--json", STORED],
    ] {
        assert_eq!(run(arguments).0, 2, "{arguments:?}");
    }
}
