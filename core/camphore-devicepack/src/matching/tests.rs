use serde_json::{Value, json};

use super::*;
use crate::tests::{example, generic, json_of};
use crate::{DEVICE, Files};

const REPORT: &str = include_str!("../../tests/data/example-phone-report.json");
/// Made with `sha256sum` from the lines that ADR 0009 describes.
const FINGERPRINT: &str = "sha256:73e247c4fc32bafcbc32e761b9fff2ac635821d6ccb5202f40b19f5a3a77bdbd";

/// A name and what it does to the report.
type Change = (&'static str, fn(&mut Value));

/// The phone of the example report, after a change to the report.
fn phone(change: impl Fn(&mut Value)) -> Phone {
    let mut report = serde_json::from_str(REPORT).unwrap();
    change(&mut report);
    Phone::from_report(report.to_string().as_bytes()).unwrap()
}

fn example_phone() -> Phone {
    phone(|_| {})
}

/// The example pack under another ID and with other values in `device.json`.
fn pack(id: &str, matches: Value, fingerprints: Value) -> DevicePack {
    let mut files: Files = example();
    let mut device = json_of(&files, DEVICE);
    device["id"] = json!(id);
    device["match"] = matches;
    device["cameraFingerprints"] = fingerprints;
    files.insert(DEVICE.to_owned(), device.to_string().into_bytes());
    DevicePack::load(id, &files).unwrap().pack
}

/// One entry for the model of the example phone, with more values.
fn entry(more: Value) -> Value {
    let mut entry = json!({ "manufacturer": "Example", "model": "EX100" });
    let more = more.as_object().unwrap().clone();
    entry.as_object_mut().unwrap().extend(more);
    entry
}

fn packs(others: Vec<DevicePack>) -> Result<Packs, String> {
    let generic = DevicePack::load(GENERIC, &generic()).unwrap().pack;
    Packs::new([vec![generic], others].concat())
}

/// The kind of match and the ID of the pack.
fn found(packs: &Packs, phone: &Phone) -> (&'static str, String) {
    let (kind, pack) = match packs.find(phone) {
        Match::Confirmed(pack) => ("confirmed", pack),
        Match::Unconfirmed(pack) => ("unconfirmed", pack),
        Match::Generic(pack) => ("generic", pack),
    };
    (kind, pack.device.id.clone())
}

#[test]
fn the_fingerprint_follows_adr_0009() {
    assert_eq!(example_phone().camera_fingerprint(), Some(FINGERPRINT));
}

#[test]
fn only_the_cameras_of_the_phone_change_the_fingerprint() {
    let same: [Change; 4] = [
        ("order of the cameras", |it| {
            it["cameras"].as_array_mut().unwrap().reverse()
        }),
        ("order of the physical IDs", |it| {
            it["cameras"][0]["details"]["physicalIds"] = json!(["10", "3", "2"])
        }),
        ("no USB camera", |it| {
            drop(it["cameras"].as_array_mut().unwrap().remove(2))
        }),
        ("an Android update", |it| {
            it["device"]["androidRelease"] = json!("16")
        }),
    ];
    for (name, change) in same {
        assert_eq!(
            phone(change).camera_fingerprint(),
            Some(FINGERPRINT),
            "{name}"
        );
    }

    let other: [Change; 5] = [
        ("a camera is gone", |it| {
            drop(it["cameras"].as_array_mut().unwrap().pop())
        }),
        ("another ID", |it| it["cameras"][1]["id"] = json!("4")),
        ("another physical ID", |it| {
            it["cameras"][0]["details"]["physicalIds"] = json!(["2", "3"])
        }),
        ("another pixel array", |it| {
            it["cameras"][1]["details"]["sensor"]["arrays"]["pixelArray"]["width"] = json!(3296)
        }),
        ("another active array", |it| {
            it["cameras"][1]["details"]["sensor"]["arrays"]["activeArray"]["left"] = json!(8)
        }),
    ];
    for (name, change) in other {
        let phone = phone(change);
        let fingerprint = phone.camera_fingerprint();
        assert!(fingerprint.is_some_and(|it| it != FINGERPRINT), "{name}");
    }
}

#[test]
fn a_camera_that_cannot_be_read_leaves_no_fingerprint() {
    let phone = phone(|it| it["cameras"][1]["details"] = json!(null));
    assert_eq!(phone.camera_fingerprint(), None);
}

#[test]
fn other_json_is_not_a_phone() {
    for json in ["", "{}", r#"{ "schema": "camphore.profile/1" }"#] {
        assert!(Phone::from_report(json.as_bytes()).is_err(), "{json}");
    }
    let newer = REPORT.replace("capability-report/1", "capability-report/2");
    let error = Phone::from_report(newer.as_bytes()).unwrap_err();
    assert_eq!(
        error,
        r#"not a capability report: "camphore.capability-report/2""#
    );
}

#[test]
fn the_cameras_decide_if_a_match_is_confirmed() {
    let other = format!("sha256:{}", "0".repeat(64));
    let phone_without = phone(|it| it["cameras"][0]["details"] = json!(null));
    let cases = [
        ("confirmed", json!([FINGERPRINT]), example_phone()),
        ("confirmed", json!([other, FINGERPRINT]), example_phone()),
        ("unconfirmed", json!([other]), example_phone()),
        ("unconfirmed", json!(null), example_phone()),
        ("unconfirmed", json!([FINGERPRINT]), phone_without.clone()),
        ("unconfirmed", json!(null), phone_without),
    ];
    for (kind, fingerprints, phone) in cases {
        let packs = packs(vec![pack("a", json!([entry(json!({}))]), fingerprints)]).unwrap();
        assert_eq!(found(&packs, &phone), (kind, "a".to_owned()));
    }
}

#[test]
fn every_named_value_must_be_the_same() {
    let cases = [
        (true, entry(json!({}))),
        (
            true,
            entry(json!({ "device": "ex100", "product": "ex100_global" })),
        ),
        (false, entry(json!({ "model": "ex100" }))),
        (false, entry(json!({ "manufacturer": "Other" }))),
        (
            false,
            entry(json!({ "device": "ex100", "product": "ex100_eu" })),
        ),
        (false, entry(json!({ "device": "ex10" }))),
    ];
    for (fits, entry) in cases {
        let name = entry.to_string();
        let packs = packs(vec![pack("a", json!([entry]), json!([FINGERPRINT]))]).unwrap();
        let expected = if fits {
            ("confirmed", "a")
        } else {
            ("generic", "generic")
        };
        let (kind, id) = found(&packs, &example_phone());
        assert_eq!((kind, id.as_str()), expected, "{name}");
    }
}

#[test]
fn the_entry_that_names_more_values_wins() {
    let wide = pack("wide", json!([entry(json!({}))]), json!([FINGERPRINT]));
    let narrow = pack(
        "narrow",
        json!([{ "manufacturer": "Other", "model": "Other" }, entry(json!({ "device": "ex100" }))]),
        json!(null),
    );
    for order in [[wide.clone(), narrow.clone()], [narrow, wide]] {
        let packs = packs(order.into()).unwrap();
        let expected = ("unconfirmed", "narrow".to_owned());
        assert_eq!(found(&packs, &example_phone()), expected);
        let other_variant = phone(|it| it["device"]["device"] = json!("ex100b"));
        let expected = ("confirmed", "wide".to_owned());
        assert_eq!(found(&packs, &other_variant), expected);
    }
}

#[test]
fn packs_that_fit_a_phone_equally_well_are_refused() {
    let cases = [
        (true, json!({}), json!({})),
        (true, json!({ "device": "a" }), json!({ "device": "a" })),
        (true, json!({ "device": "a" }), json!({ "product": "b" })),
        (false, json!({ "device": "a" }), json!({ "device": "b" })),
        (false, json!({}), json!({ "device": "a" })),
        (false, json!({ "model": "EX101" }), json!({})),
        (false, json!({ "manufacturer": "Other" }), json!({})),
        (
            false,
            json!({ "device": "a", "product": "x" }),
            json!({ "device": "a", "product": "y" }),
        ),
    ];
    for (tie, a, b) in cases {
        let name = format!("{a} {b}");
        let other = json!({ "manufacturer": "Other", "model": "Other", "device": "c" });
        let result = packs(vec![
            pack("a", json!([entry(a)]), json!(null)),
            pack("b", json!([other, entry(b)]), json!(null)),
        ]);
        let expected = tie.then(|| "a and b can match the same phone".to_owned());
        assert_eq!(result.err(), expected, "{name}");
    }
}

#[test]
fn there_is_exactly_one_generic_pack() {
    let generic = DevicePack::load(GENERIC, &generic()).unwrap().pack;
    assert!(Packs::new(vec![]).is_err());
    assert!(Packs::new(vec![generic.clone(), generic.clone()]).is_err());
    assert!(Packs::new(vec![generic]).is_ok());
}
