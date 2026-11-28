use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;
use talune_protocol::methods;

fn schema() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/v1/message.schema.json");
    let text = std::fs::read_to_string(path).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn crate_methods() -> BTreeSet<String> {
    methods::ALL
        .iter()
        .map(|method| (*method).to_owned())
        .collect()
}

fn branch_methods(schema: &Value, section: &str) -> Vec<String> {
    schema["$defs"][section]["allOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|branch| {
            branch["if"]["properties"]["method"]["const"]
                .as_str()
                .unwrap_or_else(|| panic!("ramo de {section} sem if.properties.method.const"))
                .to_owned()
        })
        .collect()
}

fn assert_covers_crate(label: &str, declared: &BTreeSet<String>) {
    let expected = crate_methods();
    let missing: Vec<&String> = expected.difference(declared).collect();
    let extra: Vec<&String> = declared.difference(&expected).collect();
    assert!(
        missing.is_empty(),
        "{label} sem ramo para método do crate: {missing:?}"
    );
    assert!(
        extra.is_empty(),
        "{label} declarou método fora de methods::ALL: {extra:?}"
    );
}

#[test]
fn request_and_response_branches_match_crate_methods() {
    let schema = schema();
    for section in ["request", "response"] {
        let declared = branch_methods(&schema, section);
        let unique: BTreeSet<String> = declared.iter().cloned().collect();
        assert_eq!(
            declared.len(),
            unique.len(),
            "{section} tem ramo de método duplicado"
        );
        assert_covers_crate(section, &unique);
    }
}

#[test]
fn method_enum_matches_crate_methods() {
    let schema = schema();
    let declared: BTreeSet<String> = schema["$defs"]["requestMethod"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    assert_covers_crate("requestMethod", &declared);
}

#[test]
fn request_and_response_use_the_closed_method_set() {
    let schema = schema();
    for section in ["request", "response"] {
        assert_eq!(
            schema["$defs"][section]["properties"]["method"]["$ref"], "#/$defs/requestMethod",
            "{section}.method não usa o conjunto fechado de métodos"
        );
    }
}

#[test]
fn undeclared_method_is_not_in_the_schema_method_set() {
    let schema = schema();
    let declared = schema["$defs"]["requestMethod"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect::<BTreeSet<_>>();
    assert!(!declared.contains("talune.invented"));
}

#[test]
#[should_panic(expected = "sem ramo para método do crate")]
fn parity_check_detects_a_missing_branch() {
    let schema = schema();
    let declared: BTreeSet<String> = branch_methods(&schema, "request")
        .into_iter()
        .filter(|method| method != methods::QUALITY_SET)
        .collect();
    assert_covers_crate("request", &declared);
}
