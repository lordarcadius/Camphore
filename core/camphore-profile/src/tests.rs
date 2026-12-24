use std::path::Path;
use std::{env, fs};

use serde_json::{Value, json};

use super::*;

/// The example of PRD 17.2, with a complete hash.
const EXAMPLE: &str = include_str!("../tests/data/natural-detail.json");

fn example() -> Value {
    serde_json::from_str(EXAMPLE).unwrap()
}

/// The example with the value at `pointer` replaced or added.
fn with(pointer: &str, value: Value) -> Value {
    let mut profile = example();
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    profile.pointer_mut(parent).unwrap()[key] = value;
    profile
}

fn without(key: &str) -> Value {
    let mut profile = example();
    profile.as_object_mut().unwrap().remove(key).unwrap();
    profile
}

fn load(profile: &Value) -> Result<Loaded, ProfileError> {
    Profile::from_json(profile.to_string().as_bytes())
}

/// Run with `UPDATE_SCHEMAS=1` to write the files.
#[test]
fn the_committed_schemas_match_the_types() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    let stages = stage_schemas().map(|(stage, it)| (format!("stages/{stage}.schema.json"), it));
    let profile = ("profile.schema.json".to_owned(), json_schema());
    for (name, schema) in stages.into_iter().chain([profile]) {
        let file = folder.join(&name);
        if env::var_os("UPDATE_SCHEMAS").is_some() {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, format!("{schema:#}\n")).unwrap();
        }
        let committed: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert!(
            committed == schema,
            "{name} is old. Run: UPDATE_SCHEMAS=1 cargo test -p camphore-profile"
        );
    }
}

#[test]
fn the_schema_and_the_loader_agree() {
    let schema = jsonschema::validator_for(&json_schema()).unwrap();
    let hash = |hash: &str| with("/files/README.md", json!(hash));
    let cases = [
        (true, "the example", example()),
        (true, "no modes", with("/modes", json!({}))),
        (true, "a null", with("/author", json!(null))),
        (true, "no scope", without("scope")),
        (true, "empty requires", with("/requires", json!({}))),
        (
            true,
            "only an intensity",
            with("/modes/photo/look", json!({ "intensity": 1 })),
        ),
        (true, "all modes", {
            let mode = example()["modes"]["photo"].clone();
            let modes = json!({ "photo": mode, "night": mode, "portrait": mode, "selfie": mode, "video": mode });
            with("/modes", modes)
        }),
        (false, "not an object", json!([])),
        (false, "a profile as a list", {
            let keys = ["schema", "id", "name", "author", "description", "license"];
            let mut list: Vec<Value> = keys.iter().map(|key| example()[key].clone()).collect();
            list.extend([
                json!(null),
                json!(null),
                json!(null),
                json!({}),
                json!(null),
            ]);
            json!(list)
        }),
        (
            false,
            "modes as a list",
            with("/modes", json!([null, null, null, null, null])),
        ),
        (
            false,
            "a mode as a list",
            with("/modes/photo", json!([null, null])),
        ),
        (
            false,
            "a stage as a list",
            with("/modes/photo/pipeline/tone", json!([true, null])),
        ),
        (
            false,
            "a look as a list",
            with("/modes/photo/look", json!(["natural", 0.9])),
        ),
        (
            false,
            "requires as a list",
            with("/requires", json!([null])),
        ),
        (
            false,
            "scope as an object",
            with("/scope", json!({ "full": null })),
        ),
        (false, "no schema", without("schema")),
        (false, "no id", without("id")),
        (false, "no name", without("name")),
        (false, "no modes key", without("modes")),
        (false, "an unknown key", with("/extra", json!(1))),
        (false, "an unknown mode", with("/modes/panorama", json!({}))),
        (
            true,
            "a stage without a schema",
            with(
                "/modes/photo/pipeline/preProcess",
                json!({ "params": { "a": [1] } }),
            ),
        ),
        (
            true,
            "a null parameter",
            with("/modes/photo/pipeline/tone/params/shadowLift", json!(null)),
        ),
        (
            false,
            "an unknown stage",
            with("/modes/photo/pipeline/sharpen", json!({})),
        ),
        (
            false,
            "an unknown parameter",
            with("/modes/photo/pipeline/tone/params/lift", json!(0)),
        ),
        (
            false,
            "a stage that cannot be switched off",
            with(
                "/modes/photo/pipeline/preProcess",
                json!({ "enabled": false }),
            ),
        ),
        (
            false,
            "an unknown key in a mode",
            with("/modes/photo/extra", json!(1)),
        ),
        (
            false,
            "an unknown key in a stage",
            with("/modes/photo/pipeline/tone/extra", json!(1)),
        ),
        (
            false,
            "an unknown key in a look",
            with("/modes/photo/look/extra", json!(1)),
        ),
        (
            false,
            "an unknown requirement",
            with("/requires/extra", json!(1)),
        ),
        (
            false,
            "params as a list",
            with("/modes/photo/pipeline/tone/params", json!([1])),
        ),
        (false, "an unknown scope", with("/scope", json!("half"))),
        (false, "an empty name", with("/name", json!(""))),
        (false, "an empty id", with("/id", json!(""))),
        (false, "a path as id", with("/id", json!("../natural"))),
        (false, "capital letters", with("/id", json!("Natural"))),
        (false, "a line break", with("/id", json!("natural\n"))),
        (false, "a double hyphen", with("/id", json!("a--b"))),
        (
            false,
            "a wrong device",
            with("/targetDevices", json!(["OnePlus 13"])),
        ),
        (
            false,
            "a wrong look",
            with("/modes/photo/look/ref", json!("luts/a.cube")),
        ),
        (
            false,
            "a short version",
            with("/requires/appMin", json!("1.0")),
        ),
        (
            false,
            "digits of another script",
            with("/requires/appMin", json!("१.0.0")),
        ),
        (false, "a short hash", hash("sha256:e3b0")),
        (false, "no hash type", hash(&"a".repeat(64))),
        (
            false,
            "a hash in capitals",
            hash(&format!("sha256:{}", "A".repeat(64))),
        ),
    ];
    let mut wrong = Vec::new();
    for (valid, name, profile) in cases {
        if schema.is_valid(&profile) != valid {
            wrong.push(format!("schema: {name}"));
        }
        let loaded = load(&profile).map(|it| it.warnings);
        if (loaded == Ok(vec![])) != valid {
            wrong.push(format!("loader: {name}: {loaded:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Puts every odd value in every place of the example.
#[test]
fn the_schema_and_the_loader_agree_on_odd_values() {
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
    let odd_values = [
        json!(null),
        json!(true),
        json!(0),
        json!(-1),
        json!(1.5),
        json!(""),
        json!("full"),
        json!([]),
        json!([null, null]),
        json!({}),
        json!({ "full": null }),
    ];
    let schema = jsonschema::validator_for(&json_schema()).unwrap();
    let mut places = Vec::new();
    pointers(&example(), "", &mut places);
    let mut wrong = Vec::new();
    for place in &places {
        for odd in &odd_values {
            let mut profile = example();
            *profile.pointer_mut(place).unwrap() = odd.clone();
            let loads = load(&profile).is_ok_and(|it| it.warnings.is_empty());
            if schema.is_valid(&profile) != loads {
                wrong.push(format!("{place} = {odd}: the loader says {loads}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_round_trip_keeps_every_key_and_adds_none() {
    let small = json!({
        "schema": SCHEMA,
        "id": "a",
        "name": "A",
        "modes": { "night": { "pipeline": { "tone": {} } } }
    });
    for profile in [example(), small] {
        let text = load(&profile).unwrap().profile.to_json();
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), profile);
    }
}

#[test]
fn an_intensity_outside_its_range_is_clamped_and_reported() {
    let schema = jsonschema::validator_for(&json_schema()).unwrap();
    for (from, to) in [(1.5, 1.0), (-0.1, 0.0)] {
        let profile = with("/modes/photo/look/intensity", json!(from));
        assert!(!schema.is_valid(&profile));
        let loaded = load(&profile).unwrap();
        let key = "modes.photo.look.intensity".to_owned();
        assert_eq!(loaded.warnings, [Warning::Clamped { key, from, to }]);
        let look = loaded.profile.modes.photo.unwrap().look.unwrap();
        assert_eq!(look.intensity, Some(to));
    }
}

/// The parameters of all stages that have a schema: stage, name and schema of the parameter.
fn parameters() -> Vec<(&'static str, String, Value)> {
    let mut found = Vec::new();
    for (stage, schema) in stage_schemas() {
        for (name, parameter) in schema["properties"].as_object().unwrap() {
            found.push((stage, name.clone(), parameter.clone()));
        }
    }
    found
}

#[test]
fn every_parameter_has_a_range_a_default_a_unit_and_a_description() {
    let defaults = serde_json::to_value(Mode::stage_defaults()).unwrap();
    for (stage, name, parameter) in parameters() {
        let number = |key: &str| {
            parameter[key]
                .as_f64()
                .unwrap_or_else(|| panic!("{name}: {key}"))
        };
        let range = number("minimum")..=number("maximum");
        assert!(range.contains(&number("default")), "{name}");
        for key in ["x-unit", "description"] {
            assert!(
                parameter[key].as_str().is_some_and(|it| !it.is_empty()),
                "{name}: {key}"
            );
        }
        assert_eq!(
            defaults["pipeline"][stage]["params"][&name],
            parameter["default"]
        );
    }
}

#[test]
fn a_parameter_outside_its_range_is_clamped_and_reported() {
    let schema = jsonschema::validator_for(&json_schema()).unwrap();
    for (stage, name, parameter) in parameters() {
        for (limit, step) in [("minimum", -0.5), ("maximum", 0.5)] {
            let to = parameter[limit].as_f64().unwrap();
            let from = to + step;
            let mode = |value| json!({ "night": { "pipeline": { stage: { "params": { &name: value } } } } });
            let profile = with("/modes", mode(from));
            assert!(!schema.is_valid(&profile));
            let loaded = load(&profile).unwrap();
            let key = format!("modes.night.pipeline.{stage}.params.{name}");
            assert_eq!(loaded.warnings, [Warning::Clamped { key, from, to }]);
            assert_eq!(
                serde_json::to_value(loaded.profile.modes).unwrap(),
                mode(to)
            );
        }
    }
}

#[test]
fn parameters_without_a_schema_are_listed() {
    let loaded = load(&example()).unwrap();
    let expected = [
        "modes.photo.pipeline.denoise.params",
        "modes.photo.pipeline.detail.params",
    ];
    assert_eq!(loaded.not_checked, expected);
    let switched_off = with(
        "/modes/photo/pipeline",
        json!({ "denoise": { "enabled": false } }),
    );
    assert!(load(&switched_off).unwrap().not_checked.is_empty());
}

#[test]
fn a_newer_minor_version_loads_with_warnings() {
    let mut profile = with("/schema", json!("camphore.profile/1.7"));
    profile["modes"]["photo"]["pipeline"]["tone"]["extra"] = json!({ "a": 1 });
    profile["modes"]["photo"]["pipeline"]["sharpen"] = json!({ "enabled": true });
    let loaded = load(&profile).unwrap();
    let expected = [
        Warning::NewerVersion("camphore.profile/1.7".to_owned()),
        Warning::UnknownKey("modes.photo.pipeline.sharpen".to_owned()),
        Warning::UnknownKey("modes.photo.pipeline.tone.extra".to_owned()),
    ];
    assert_eq!(loaded.warnings, expected);
    assert_eq!(loaded.profile, load(&example()).unwrap().profile);
}

#[test]
fn other_versions_and_formats_are_refused() {
    let error = |schema: &str| load(&with("/schema", json!(schema))).unwrap_err();
    for schema in ["camphore.profile/2", "camphore.profile/10.1"] {
        assert_eq!(error(schema), ProfileError::TooNew(schema.to_owned()));
    }
    for schema in [
        "",
        "camphore.look/1",
        "camphore.profile/",
        "camphore.profile/0",
        "camphore.profile/1.",
        "camphore.profile/1.0",
        "camphore.profile/1.1.1",
        "camphore.profile/+1",
        "camphore.profile/1 ",
    ] {
        assert_eq!(error(schema), ProfileError::NotAProfile(schema.to_owned()));
    }
}

/// A JSON reader that keeps the last value would lose the first one without a warning.
#[test]
fn a_repeated_key_is_an_error() {
    for (key, repeated) in [
        (r#""name":"#, r#""name": "B", "name":"#),
        (r#""tone":"#, r#""tone": {}, "tone":"#),
        (r#""shadowLift":"#, r#""shadowLift": 1, "shadowLift":"#),
        (r#""README.md":"#, r#""README.md": "", "README.md":"#),
    ] {
        assert_eq!(EXAMPLE.matches(key).count(), 1);
        let text = EXAMPLE.replace(key, repeated);
        let error = Profile::from_json(text.as_bytes()).unwrap_err();
        assert!(error.to_string().contains("repeated key"), "{error}");
    }
}

#[test]
fn an_error_names_the_place() {
    let look = with("/modes/photo/look", json!(["natural", 0.9]));
    let detail = load(&look).unwrap_err().to_string();
    assert_eq!(detail, "invalid profile: wrong type of modes.photo.look");
}

#[test]
fn broken_input_gives_an_error() {
    let deep = |value: &str| EXAMPLE.replace("0.35", value);
    let nested = deep(&("[".repeat(100_000) + &"]".repeat(100_000)));
    let cases: [&[u8]; 6] = [
        b"",
        b"{",
        b"null",
        b"\xff\xfe",
        nested.as_bytes(),
        &[EXAMPLE.as_bytes(), b"{}"].concat(),
    ];
    for bytes in cases {
        let error = Profile::from_json(bytes).unwrap_err();
        assert!(matches!(error, ProfileError::Invalid(_)), "{error}");
    }
    assert!(Profile::from_json(deep("1e999").as_bytes()).is_err());
}
