use insta::{assert_debug_snapshot, glob, with_settings};
use json_schema_diff::diff;
use serde_json::Value;

#[test]
fn test_from_fixtures() {
    let test = |path: &std::path::Path| {
        let contents = std::fs::read_to_string(path).unwrap();
        let values: Value = serde_json::from_str(&contents).unwrap();
        let diff = diff(values["lhs"].clone(), values["rhs"].clone()).unwrap();
        with_settings!({ info => &values }, {
            assert_debug_snapshot!(diff);
        });
    };
    glob!("../tests/fixtures", "**/*.json", test);
}

#[test]
fn test_recursive_schema_no_stack_overflow() {
    let schema: Value = serde_json::json!({
        "$ref": "#/definitions/recursive_array",
        "definitions": {
            "recursive_array": {
                "type": "array",
                "items": {
                    "$ref": "#/definitions/recursive_array"
                }
            }
        }
    });

    let changes = diff(schema.clone(), schema).unwrap();
    assert!(changes.is_empty(), "expected no changes, got: {changes:?}");
}

#[test]
fn test_recursive_schema_detects_changes() {
    let lhs: Value = serde_json::json!({
        "$ref": "#/definitions/node",
        "definitions": {
            "node": {
                "type": "object",
                "properties": {
                    "value": { "type": "string" },
                    "next": { "$ref": "#/definitions/node" }
                }
            }
        }
    });
    let rhs: Value = serde_json::json!({
        "$ref": "#/definitions/node",
        "definitions": {
            "node": {
                "type": "object",
                "properties": {
                    "value": { "type": "integer" },
                    "next": { "$ref": "#/definitions/node" }
                }
            }
        }
    });

    let changes = diff(lhs, rhs).unwrap();
    assert!(!changes.is_empty(), "expected changes on recursive schema");
}
