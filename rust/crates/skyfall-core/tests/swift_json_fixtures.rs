use std::env;
use std::fs;
use std::path::PathBuf;

use skyfall_core::json::{self, JsonValue};

fn parity_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("parity")
}

fn load_manifest() -> JsonValue {
    let path = parity_dir().join("json_cases.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    json::parse(&text).unwrap_or_else(|error| panic!("invalid manifest JSON: {error}"))
}

fn load_expected() -> JsonValue {
    let path = match env::var_os("SKYFALL_SWIFT_JSON_FIXTURES") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => parity_dir().join("json_swift_expected.json"),
    };
    let text = fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read Swift JSON fixtures at {}: {error}. Generate them with \
             rust/tools/swift/JsonParityFixtures.swift or set SKYFALL_SWIFT_JSON_FIXTURES.",
            path.display()
        )
    });
    json::parse(&text).unwrap_or_else(|error| panic!("invalid Swift fixture JSON: {error}"))
}

fn cases<'a>(document: &'a JsonValue, key: &str) -> &'a [JsonValue] {
    document
        .get(key)
        .and_then(JsonValue::as_array)
        .unwrap_or_else(|| panic!("fixture document missing {key} array"))
}

fn spec_to_value(spec: &JsonValue) -> JsonValue {
    let kind = spec
        .get("t")
        .and_then(JsonValue::as_str)
        .expect("value spec without t");
    match kind {
        "string" => JsonValue::String(
            spec.get("v")
                .and_then(JsonValue::as_str)
                .expect("string spec without v")
                .to_string(),
        ),
        "int" => JsonValue::Int(
            spec.get("v")
                .and_then(JsonValue::as_str)
                .expect("int spec without v")
                .parse::<i64>()
                .expect("int spec must be a base-10 i64"),
        ),
        "number" => JsonValue::Number(match spec.get("bits") {
            Some(bits_value) => {
                let bits_text = bits_value
                    .as_str()
                    .expect("number bits must be a string");
                let bits = u64::from_str_radix(bits_text, 16).expect("number bits must be hex");
                f64::from_bits(bits)
            }
            None => spec
                .get("v")
                .and_then(JsonValue::as_str)
                .expect("number spec without v or bits")
                .parse::<f64>()
                .expect("number spec must be a float literal"),
        }),
        "bool" => JsonValue::Bool(
            spec.get("v")
                .and_then(JsonValue::as_bool)
                .expect("bool spec without v"),
        ),
        "null" => JsonValue::Null,
        "array" => JsonValue::Array(
            spec.get("v")
                .and_then(JsonValue::as_array)
                .expect("array spec without v")
                .iter()
                .map(spec_to_value)
                .collect(),
        ),
        "object" => {
            let entries = spec
                .get("v")
                .and_then(JsonValue::as_array)
                .expect("object spec without v");
            let mut members = Vec::with_capacity(entries.len());
            for entry in entries {
                let pair = entry.as_array().expect("object entry must be an array");
                assert_eq!(pair.len(), 2, "object entry must have two items");
                let key = pair[0]
                    .as_str()
                    .expect("object key must be a string")
                    .to_string();
                let value = spec_to_value(&pair[1]);
                members.push((key, value));
            }
            JsonValue::Object(members)
        }
        other => panic!("unknown value spec type {other}"),
    }
}

#[test]
fn serialization_matches_swift_fixtures() {
    let manifest = load_manifest();
    let expected = load_expected();
    let manifest_cases = cases(&manifest, "serialize");
    let expected_cases = cases(&expected, "serialize");
    assert_eq!(
        expected_cases.len(),
        manifest_cases.len(),
        "serialize case count"
    );
    for (case, expected_case) in manifest_cases.iter().zip(expected_cases) {
        let name = case
            .get("name")
            .and_then(JsonValue::as_str)
            .expect("serialize case name");
        assert_eq!(
            expected_case.get("name").and_then(JsonValue::as_str),
            Some(name),
            "serialize case order"
        );
        let value = spec_to_value(case.get("value").expect("serialize case value"));
        for (key, actual) in [
            ("compact", json::stringify(&value, false)),
            ("compact_sorted", json::stringify(&value, true)),
            ("pretty", json::pretty_string(&value, false)),
            ("pretty_sorted", json::pretty_string(&value, true)),
        ] {
            let expected_text = expected_case
                .get(key)
                .and_then(JsonValue::as_str)
                .expect("expected serialization field");
            assert_eq!(actual, expected_text, "{name} {key}");
        }
    }
}

#[test]
fn roundtrips_match_swift_fixtures() {
    let manifest = load_manifest();
    let expected = load_expected();
    let manifest_cases = cases(&manifest, "serialize");
    let expected_cases = cases(&expected, "roundtrip");
    assert_eq!(
        expected_cases.len(),
        manifest_cases.len(),
        "roundtrip case count"
    );
    for (case, expected_case) in manifest_cases.iter().zip(expected_cases) {
        let name = case
            .get("name")
            .and_then(JsonValue::as_str)
            .expect("serialize case name");
        assert_eq!(
            expected_case.get("name").and_then(JsonValue::as_str),
            Some(name),
            "roundtrip case order"
        );
        let value = spec_to_value(case.get("value").expect("serialize case value"));
        let variants = [
            ("from_compact", json::stringify(&value, false)),
            ("from_compact_sorted", json::stringify(&value, true)),
            ("from_pretty", json::pretty_string(&value, false)),
            ("from_pretty_sorted", json::pretty_string(&value, true)),
        ];
        for (key, serialized) in variants {
            let parsed = json::parse(&serialized)
                .unwrap_or_else(|error| panic!("{name} {key}: Rust reparse failed: {error}"));
            let actual = json::stringify(&parsed, false);
            let expected_text = expected_case
                .get(key)
                .and_then(JsonValue::as_str)
                .expect("expected roundtrip field");
            assert_eq!(actual, expected_text, "{name} {key}");
        }
    }
}

#[test]
fn parsing_matches_swift_fixtures() {
    let manifest = load_manifest();
    let expected = load_expected();
    let manifest_cases = cases(&manifest, "parse");
    let expected_cases = cases(&expected, "parse");
    assert_eq!(
        expected_cases.len(),
        manifest_cases.len(),
        "parse case count"
    );
    for (case, expected_case) in manifest_cases.iter().zip(expected_cases) {
        let name = case
            .get("name")
            .and_then(JsonValue::as_str)
            .expect("parse case name");
        assert_eq!(
            expected_case.get("name").and_then(JsonValue::as_str),
            Some(name),
            "parse case order"
        );
        let input = case
            .get("input")
            .and_then(JsonValue::as_str)
            .expect("parse case input");
        let expected_ok = expected_case
            .get("ok")
            .and_then(JsonValue::as_bool)
            .expect("parse ok flag");
        match json::parse(input) {
            Ok(value) => {
                assert!(
                    expected_ok,
                    "{name}: Rust parsed but Swift returned an error"
                );
                let expected_text = expected_case
                    .get("compact")
                    .and_then(JsonValue::as_str)
                    .expect("expected parse compact");
                assert_eq!(json::stringify(&value, false), expected_text, "{name}");
            }
            Err(error) => {
                assert!(
                    !expected_ok,
                    "{name}: Rust returned {error} but Swift parsed"
                );
                let expected_error = expected_case
                    .get("error")
                    .and_then(JsonValue::as_str)
                    .expect("expected parse error");
                assert_eq!(error.to_string(), expected_error, "{name}");
            }
        }
    }
}
