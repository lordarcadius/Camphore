use serde_json::{Map, Value};

use crate::{Mode, Stages};

impl Mode {
    /// The lowest layer: the default of every stage parameter that has a schema.
    pub fn stage_defaults() -> Self {
        Self {
            pipeline: Some(Stages::defaults()),
            look: None,
        }
    }

    /// The settings of one camera mode after all layers of PRD 17.1. The lowest layer comes first:
    /// stage defaults, the default profile of the device pack, the user's profile, the overrides of one shot.
    /// - A key that a layer does not set, or sets to `null`, keeps the value of the layer below.
    /// - Objects merge by key. Every other value replaces the one below, arrays too.
    pub fn resolve<'a>(layers: impl IntoIterator<Item = &'a Self>) -> Self {
        let mut result = Value::Object(Map::new());
        for layer in layers {
            let layer = serde_json::to_value(layer).expect("a mode has only string keys");
            merge(&mut result, layer);
        }
        serde_json::from_value(result).expect("merged modes have the shape of a mode")
    }
}

fn merge(below: &mut Value, above: Value) {
    let Value::Object(above) = above else {
        *below = above;
        return;
    };
    if !below.is_object() {
        *below = Value::Object(Map::new());
    }
    for (key, value) in above {
        if !value.is_null() {
            merge(&mut below[key], value);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Resolves layers that are written as JSON, the lowest first.
    fn resolve(layers: &[Value]) -> Value {
        let layers: Vec<Mode> = layers
            .iter()
            .map(|it| serde_json::from_value(it.clone()).unwrap())
            .collect();
        serde_json::to_value(Mode::resolve(&layers)).unwrap()
    }

    fn params(params: Value) -> Value {
        json!({ "pipeline": { "denoise": { "params": params } } })
    }

    #[test]
    fn the_four_layers_apply_in_order() {
        let defaults = json!({
            "pipeline": {
                "denoise": { "enabled": true, "params": { "luma": 0.5, "chroma": 0.5 } },
                "detail": { "enabled": true, "params": { "texture": 0.5 } },
            },
            "look": { "ref": "neutral", "intensity": 1.0 },
        });
        let pack =
            json!({ "pipeline": { "denoise": { "params": { "luma": 0.4, "chroma": 0.6 } } } });
        let profile = json!({
            "pipeline": { "denoise": { "params": { "luma": 0.2 } }, "color": { "enabled": true } },
            "look": { "intensity": 0.9 },
        });
        let shot = json!({ "pipeline": { "detail": { "enabled": false } } });
        assert_eq!(
            resolve(&[defaults, pack, profile, shot]),
            json!({
                "pipeline": {
                    "denoise": { "enabled": true, "params": { "luma": 0.2, "chroma": 0.6 } },
                    "detail": { "enabled": false, "params": { "texture": 0.5 } },
                    "color": { "enabled": true },
                },
                "look": { "ref": "neutral", "intensity": 0.9 },
            })
        );
    }

    #[test]
    fn values_merge_by_their_kind() {
        let cases = [
            (
                "objects merge by key",
                json!({ "a": { "x": 1, "y": 2 } }),
                json!({ "a": { "y": 3 } }),
                json!({ "a": { "x": 1, "y": 3 } }),
            ),
            (
                "an array is replaced",
                json!({ "a": [1, 2, 3] }),
                json!({ "a": [4] }),
                json!({ "a": [4] }),
            ),
            (
                "an empty array is a value",
                json!({ "a": [1, 2] }),
                json!({ "a": [] }),
                json!({ "a": [] }),
            ),
            (
                "objects in an array do not merge",
                json!({ "a": [{ "x": 1 }] }),
                json!({ "a": [{ "y": 2 }] }),
                json!({ "a": [{ "y": 2 }] }),
            ),
            (
                "a null keeps the value below",
                json!({ "a": 1 }),
                json!({ "a": null }),
                json!({ "a": 1 }),
            ),
            (
                "a null alone sets nothing",
                json!({}),
                json!({ "a": null, "b": { "c": null } }),
                json!({ "b": {} }),
            ),
            (
                "zero and false are values",
                json!({ "a": 1, "b": true }),
                json!({ "a": 0, "b": false }),
                json!({ "a": 0, "b": false }),
            ),
            (
                "an object replaces a number",
                json!({ "a": 1 }),
                json!({ "a": { "x": 1 } }),
                json!({ "a": { "x": 1 } }),
            ),
            (
                "a number replaces an object",
                json!({ "a": { "x": 1 } }),
                json!({ "a": 1 }),
                json!({ "a": 1 }),
            ),
        ];
        for (name, below, above, expected) in cases {
            assert_eq!(
                resolve(&[params(below), params(above)]),
                params(expected),
                "{name}"
            );
        }
    }

    #[test]
    fn empty_layers_change_nothing() {
        let settings =
            json!({ "pipeline": { "tone": { "enabled": false } }, "look": { "ref": "natural" } });
        let empty = json!({});
        assert_eq!(resolve(&[]), empty);
        assert_eq!(resolve(&[empty.clone(), settings.clone(), empty]), settings);
    }
}
