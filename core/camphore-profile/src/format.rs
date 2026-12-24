//! The rules that every Camphore data file follows (ADR 0007). Device packs use them too.

use std::fmt;

use serde::Deserialize;
use serde::Serialize;
use serde::de::{DeserializeOwned, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_ignored::Path;
use serde_json::{Map, Value};

/// Lowercase letters, digits and single hyphens.
pub const SLUG: &str = "^[a-z0-9]+(-[a-z0-9]+)*$";
/// Three numbers, such as 1.0.0.
pub const VERSION: &str = "^[0-9]+\\.[0-9]+\\.[0-9]+$";
/// A SHA-256 hash.
pub const HASH: &str = "^sha256:[0-9a-f]{64}$";

/// A JSON file without repeated keys.
pub struct Document<'a> {
    text: &'a str,
    value: Value,
}

impl<'a> Document<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let UniqueKeys(value) = serde_json::from_str(text).map_err(|e| e.to_string())?;
        Ok(Self { text, value })
    }

    pub fn schema(&self) -> Option<&str> {
        self.value.get("schema")?.as_str()
    }

    /// Gives the typed content and the paths of the keys that the type does not know.
    pub fn read<T: Serialize + DeserializeOwned>(&self) -> Result<(T, Vec<String>), String> {
        let mut unknown = Vec::new();
        let mut json = serde_json::Deserializer::from_str(self.text);
        let content: T =
            serde_ignored::deserialize(&mut json, |path| unknown.push(key_path(&path)))
                .map_err(|e| e.to_string())?;
        let loaded = serde_json::to_value(&content).map_err(|e| e.to_string())?;
        match find_other_type(&self.value, &loaded) {
            Some(key) => Err(format!("wrong type of {key}")),
            None => Ok((content, unknown)),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum FormatVersion {
    Current,
    NewerMinor,
    NewerMajor,
    OtherFormat,
}

impl FormatVersion {
    /// Compares `schema` with version 1.0 of `format`. That is written as `/1`, and a later minor version as `/1.1`.
    pub fn of(schema: &str, format: &str) -> Self {
        let version = schema
            .strip_prefix(format)
            .and_then(|rest| rest.strip_prefix('/'));
        let Some(version) = version else {
            return Self::OtherFormat;
        };
        let (major, minor) = match version.split_once('.') {
            Some((major, minor)) => (major, Some(minor)),
            None => (version, None),
        };
        let is_number = |text: &str| !text.starts_with('0') && is_digits(text);
        match (major, minor) {
            _ if !is_number(major) || !minor.is_none_or(is_number) => Self::OtherFormat,
            ("1", None) => Self::Current,
            ("1", Some(_)) => Self::NewerMinor,
            _ => Self::NewerMajor,
        }
    }
}

pub fn is_slug(text: &str) -> bool {
    text.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

pub fn is_version(text: &str) -> bool {
    text.split('.').count() == 3 && text.split('.').all(is_digits)
}

pub fn is_hash(text: &str) -> bool {
    text.strip_prefix("sha256:").is_some_and(|hash| {
        hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// The path without the marks that `serde_ignored` adds for optional values.
fn key_path(path: &Path) -> String {
    match path {
        Path::Root => String::new(),
        Path::Seq { parent, index } => join(&key_path(parent), &index.to_string()),
        Path::Map { parent, key } => join(&key_path(parent), key),
        Path::Some { parent }
        | Path::NewtypeStruct { parent }
        | Path::NewtypeVariant { parent } => key_path(parent),
    }
}

fn join(parent: &str, child: &str) -> String {
    match (parent, child) {
        ("", path) | (path, "") => path.to_owned(),
        _ => format!("{parent}.{child}"),
    }
}

/// Finds the first value that has another JSON type in `loaded` than in `file`.
///
/// Serde also reads a struct from a list, and a name from an object. The JSON Schema allows neither.
fn find_other_type(file: &Value, loaded: &Value) -> Option<String> {
    match (file, loaded) {
        (Value::Object(file), Value::Object(loaded)) => loaded
            .iter()
            .find_map(|(key, value)| Some(join(key, &find_other_type(file.get(key)?, value)?))),
        (Value::Array(file), Value::Array(loaded)) => {
            (0..)
                .zip(file.iter().zip(loaded))
                .find_map(|(i, (file, loaded))| {
                    Some(join(&i.to_string(), &find_other_type(file, loaded)?))
                })
        }
        _ if std::mem::discriminant(file) == std::mem::discriminant(loaded) => None,
        _ => Some(String::new()),
    }
}

/// Any JSON value in which no object has the same key twice.
struct UniqueKeys(Value);

impl<'de> Deserialize<'de> for UniqueKeys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueKeysVisitor).map(Self)
    }
}

struct UniqueKeysVisitor;

impl<'de> Visitor<'de> for UniqueKeysVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON")
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut list = Vec::new();
        while let Some(UniqueKeys(value)) = seq.next_element()? {
            list.push(value);
        }
        Ok(list.into())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        let mut map = Map::new();
        while let Some((key, UniqueKeys(value))) = entries.next_entry::<String, _>()? {
            if map.contains_key(&key) {
                return Err(Error::custom(format!("repeated key {key:?}")));
            }
            map.insert(key, value);
        }
        Ok(map.into())
    }
}
