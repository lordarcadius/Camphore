use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../core/camphore-devicepack/tests/data/example-phone"
);

/// Exit code and output of `camphore-cli` with these arguments.
fn run(arguments: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_camphore-cli"))
        .args(arguments)
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap(),
    )
}

/// A copy of the example that a test can change. Each test needs its own `test` name.
fn copy_of_example(test: &str) -> PathBuf {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    let pack = folder.join("example-phone");
    copy(Path::new(EXAMPLE), &pack);
    pack
}

#[test]
fn a_valid_pack_exits_with_0() {
    assert_eq!(
        run(&["verify-pack", EXAMPLE]),
        (0, "example-phone: valid\n".to_owned())
    );
}

#[test]
fn problems_are_printed_and_exit_with_1() {
    let pack = copy_of_example("problems");
    fs::write(
        pack.join("lenses/main.json"),
        r#"{ "cameraId": "0", "zoomRatio": 2 }"#,
    )
    .unwrap();
    fs::write(pack.join("run.sh"), "").unwrap();
    let (code, text) = run(&["verify-pack", pack.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "error: run.sh: a pack has no such file\n\
         error: lenses/main.json: zoomRatio of the main lens must be 1\n\
         example-phone: not valid\n"
    );
}

#[test]
fn json_output_has_every_list() {
    let pack = copy_of_example("json");
    fs::write(pack.join("quirks.json"), "{}").unwrap();
    let (code, text) = run(&["verify-pack", "--json", pack.to_str().unwrap()]);
    let result: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(code, 0);
    assert_eq!(
        result,
        serde_json::json!({ "valid": true, "problems": [], "warnings": [], "notChecked": ["quirks.json"] })
    );
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_is_a_problem() {
    let pack = copy_of_example("link");
    std::os::unix::fs::symlink("/etc/hostname", pack.join("quirks.json")).unwrap();
    let (code, text) = run(&["verify-pack", pack.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(
        text.contains("quirks.json: a pack cannot have symbolic links"),
        "{text}"
    );
}

#[test]
fn a_command_that_cannot_run_exits_with_2() {
    for arguments in [
        &[][..],
        &["verify-pack"],
        &["verify-pack", "--fast", EXAMPLE],
        &["other", EXAMPLE],
        &["verify-pack", "no-such-folder"],
    ] {
        assert_eq!(run(arguments).0, 2, "{arguments:?}");
    }
}
