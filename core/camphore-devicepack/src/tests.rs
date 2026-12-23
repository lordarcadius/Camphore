use std::path::Path;
use std::{env, fs};

use serde_json::json;

use super::*;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const ID: &str = "example-phone";
const MAIN: &str = "lenses/main.json";
const MAIN_COLOR: &str = "calibration/color/main.json";
const PROFILE: &str = "profiles/default.camprofile/profile.json";

fn example() -> Files {
    let folder = Path::new(ROOT).join("tests/data").join(ID);
    [
        DEVICE,
        CAPABILITIES,
        "README.md",
        MAIN,
        "lenses/telephoto.json",
        "lenses/front.json",
        MAIN_COLOR,
        PROFILE,
    ]
    .map(|path| (path.to_owned(), fs::read(folder.join(path)).unwrap()))
    .into()
}

fn json_of(files: &Files, path: &str) -> Value {
    serde_json::from_slice(&files[path]).unwrap()
}

/// The example pack with the value at `pointer` of one file replaced or added.
fn with(path: &str, pointer: &str, value: Value) -> Files {
    let mut files = example();
    let mut content = json_of(&files, path);
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    match content.pointer_mut(parent).unwrap() {
        Value::Array(list) => list[key.parse::<usize>().unwrap()] = value,
        object => object[key] = value,
    }
    files.insert(path.to_owned(), content.to_string().into_bytes());
    files
}

fn with_file(path: &str) -> Files {
    let mut files = example();
    files.insert(path.to_owned(), b"{}".to_vec());
    files
}

fn without_file(path: &str) -> Files {
    let mut files = example();
    files.remove(path).unwrap();
    files
}

fn problems(files: &Files) -> Vec<String> {
    match DevicePack::load(ID, files) {
        Ok(_) => Vec::new(),
        Err(DevicePackError::Invalid(problems)) => problems.iter().map(Note::to_string).collect(),
        Err(error) => panic!("{error}"),
    }
}

/// Run with `UPDATE_SCHEMAS=1` to write the files.
#[test]
fn the_committed_schemas_match_the_types() {
    let folder = Path::new(ROOT).join("../../schemas/device-pack");
    for (name, schema) in json_schemas() {
        let file = folder.join(name);
        if env::var_os("UPDATE_SCHEMAS").is_some() {
            fs::create_dir_all(&folder).unwrap();
            fs::write(&file, format!("{schema:#}\n")).unwrap();
        }
        let committed: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert!(
            committed == schema,
            "{name} is old. Run: UPDATE_SCHEMAS=1 cargo test -p camphore-devicepack"
        );
    }
}

#[test]
fn the_example_loads_without_a_warning() {
    let loaded = DevicePack::load(ID, &example()).unwrap();
    assert!(loaded.warnings.is_empty() && loaded.not_checked.is_empty());
    let pack = loaded.pack;
    assert_eq!(pack.device.status, Status::Experimental);
    assert_eq!(pack.lens("telephoto").unwrap().zoom_ratio, 3.0);
    assert_eq!(pack.lens("ultrawide"), None);
    assert_eq!(pack.color["main"].illuminants[1].temperature_k, 6504.0);
    assert_eq!(pack.capabilities.physical_streams, Some(true));
    assert_eq!(pack.profiles["default"].id, "example-phone-default");
}

/// Changes every place of `path` in many ways, and compares the schema with the loader.
/// The loader can be stricter only for the two color rules that a JSON Schema cannot hold.
fn compare_with_schema<T: PackFile + Serialize + DeserializeOwned>(path: &str, schema: &str) {
    fn pointers(value: &Value, path: &str, found: &mut Vec<String>) {
        found.push(path.to_owned());
        match value {
            Value::Object(map) => map
                .iter()
                .for_each(|(key, value)| pointers(value, &format!("{path}/{key}"), found)),
            Value::Array(list) => (0..)
                .zip(list)
                .for_each(|(i, value)| pointers(value, &format!("{path}/{i}"), found)),
            _ => {}
        }
    }
    let schemas = BTreeMap::from(json_schemas());
    let schema = jsonschema::validator_for(&schemas[schema]).unwrap();
    let example = json_of(&example(), path);
    let mut places = Vec::new();
    pointers(&example, "", &mut places);

    let mut changed = vec![example.clone()];
    for place in &places {
        let mut change = |edit: &dyn Fn(&mut Value)| {
            let mut copy = example.clone();
            edit(copy.pointer_mut(place).unwrap());
            changed.push(copy);
        };
        for odd in [
            json!(null),
            json!(true),
            json!(0),
            json!(-1),
            json!(1.5),
            json!(1e6),
            json!(""),
            json!("1.0"),
            json!("a b"),
            json!("verified"),
            json!([]),
            json!([null, null]),
            json!([""]),
            json!({}),
            json!({ "verified": null }),
        ] {
            change(&|it| *it = odd.clone());
        }
        match example.pointer(place).unwrap() {
            Value::Object(map) => {
                change(&|it| it["extra"] = json!(1));
                for key in map.keys() {
                    change(&|it| drop(it.as_object_mut().unwrap().remove(key)));
                }
            }
            Value::Array(_) => {
                change(&|it| drop(it.as_array_mut().unwrap().pop()));
                change(&|it| it.as_array_mut().unwrap().push(json!(1)));
            }
            _ => {}
        }
    }

    let mut wrong = Vec::new();
    for content in changed {
        let text = content.to_string();
        let file = Document::parse(text.as_bytes()).unwrap();
        let mut problems = match file.read::<T>() {
            Ok((value, unknown)) => [value.broken_rules(), unknown].concat(),
            Err(message) => vec![message],
        };
        if let Some(schema) = file.schema().filter(|it| *it != "camphore.device-pack/1") {
            problems.push(format!("wrong schema {schema}"));
        }
        let only_color_rules = !problems.is_empty()
            && problems
                .iter()
                .all(|it| it.contains("must add up to") || it.contains("must come first"));
        if schema.is_valid(&content) != problems.is_empty() && !only_color_rules {
            wrong.push(format!("{text}: {problems:?}"));
        }
    }
    assert!(wrong.is_empty(), "{path}: {wrong:#?}");
}

#[test]
fn the_schemas_and_the_loader_agree() {
    compare_with_schema::<Device>(DEVICE, "device.schema.json");
    compare_with_schema::<Capabilities>(CAPABILITIES, "capabilities.schema.json");
    compare_with_schema::<Lens>(MAIN, "lens.schema.json");
    compare_with_schema::<ColorCalibration>(MAIN_COLOR, "color.schema.json");
}

#[test]
fn each_broken_rule_is_reported_with_its_file() {
    let matrix = "/illuminants/0/forwardMatrix";
    let transposed = json!([[0.66, 0.28, 0.02], [0.2, 0.72, 0.05], [0.1042, 0.0, 0.7549]]);
    let cases = [
        (
            with(DEVICE, "/id", json!("other")),
            r#"device.json: id is "other", but the folder is "example-phone""#,
        ),
        (
            with(DEVICE, "/version", json!("1")),
            "device.json: version must look like 1.0.0",
        ),
        (
            with(DEVICE, "/match", json!([])),
            "device.json: match is empty",
        ),
        (
            with(DEVICE, "/extra", json!(1)),
            "device.json: unknown key extra",
        ),
        (
            with(DEVICE, "/match/1", json!(["Example", "EX101", null, null])),
            "device.json: wrong type of match.1",
        ),
        (
            with(CAPABILITIES, "/lenses/wide", json!({})),
            "capabilities.json: needs lenses/wide.json, which is missing",
        ),
        (
            with(MAIN, "/zoomRatio", json!(2)),
            "lenses/main.json: zoomRatio of the main lens must be 1",
        ),
        (
            with(MAIN, "/zoomRatio", json!(0)),
            "lenses/main.json: zoomRatio must be from 0.1 to 100",
        ),
        (
            with(MAIN_COLOR, "/illuminants/0/temperatureK", json!(7000)),
            "calibration/color/main.json: the light with the lower temperatureK must come first",
        ),
        (
            with(MAIN_COLOR, "/illuminants/0/temperatureK", json!(90)),
            "calibration/color/main.json: temperatureK must be from 1000 to 25000",
        ),
        (
            with(MAIN_COLOR, matrix, transposed),
            "calibration/color/main.json: the rows of forwardMatrix must add up to 0.9642, 1 and 0.8249",
        ),
        (
            with(PROFILE, "/extra", json!(1)),
            "profiles/default.camprofile/profile.json: invalid profile: unknown keys: extra",
        ),
        (without_file(DEVICE), "device.json: missing"),
        (without_file(CAPABILITIES), "capabilities.json: missing"),
        (
            without_file(MAIN),
            "device.json: needs lenses/main.json, which is missing",
        ),
        (
            with_file("calibration/noise/wide.json"),
            "calibration/noise/wide.json: needs lenses/wide.json, which is missing",
        ),
        (
            with_file("lenses/Main.json"),
            "lenses/Main.json: a pack has no such file",
        ),
        (with_file("run.sh"), "run.sh: a pack has no such file"),
        (
            with_file("../device.json"),
            "../device.json: a pack has no such file",
        ),
    ];
    for (files, expected) in cases {
        let found = problems(&files);
        assert!(
            found.iter().any(|it| it == expected),
            "{expected}: {found:#?}"
        );
    }
}

#[test]
fn every_problem_is_reported_at_once() {
    let mut files = with(DEVICE, "/version", json!("1"));
    files.insert(MAIN.to_owned(), b"{".to_vec());
    files.insert("run.sh".to_owned(), Vec::new());
    let found = problems(&files);
    assert_eq!(found.len(), 3, "{found:#?}");
}

#[test]
fn a_file_without_a_format_is_listed_as_not_checked() {
    for path in [
        "calibration/noise/main.json",
        "policy/budgets.json",
        "quirks.json",
        "tests/expectations.json",
        "profiles/default.camprofile/luts/a.cube",
    ] {
        let loaded = DevicePack::load(ID, &with_file(path)).unwrap();
        assert_eq!(loaded.not_checked, [path]);
    }
}

#[test]
fn a_newer_minor_version_turns_unknown_content_into_warnings() {
    let mut files = with(DEVICE, "/schema", json!("camphore.device-pack/1.2"));
    files.insert("new.json".to_owned(), Vec::new());
    let mut lens = json_of(&files, MAIN);
    lens["extra"] = json!(1);
    files.insert(MAIN.to_owned(), lens.to_string().into_bytes());
    let loaded = DevicePack::load(ID, &files).unwrap();
    let warnings: Vec<String> = loaded.warnings.iter().map(Note::to_string).collect();
    assert_eq!(
        warnings,
        [
            "device.json: made for a newer version",
            "lenses/main.json: unknown key extra",
            "new.json: a pack has no such file"
        ]
    );
}

#[test]
fn other_versions_and_formats_are_refused() {
    let error = |schema: &str| {
        let files = with(DEVICE, "/schema", json!(schema));
        DevicePack::load(ID, &files).unwrap_err()
    };
    let newer = "camphore.device-pack/2";
    assert_eq!(error(newer), DevicePackError::TooNew(newer.to_owned()));
    let profile = "camphore.profile/1";
    assert_eq!(
        error(profile),
        DevicePackError::NotAPack(profile.to_owned())
    );
}
