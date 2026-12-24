use insta::{assert_debug_snapshot, glob, with_settings};
use json_schema_diff::{diff, ChangeKind};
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
fn object_any_of_equals_property_with_multiple_types() {
    let lhs = serde_json::json!({
        "anyOf": [
            {"properties": {"foo": {"type": "integer"}}},
            {"properties": {"foo": {"type": "string"}}}
        ]
    });
    let rhs = serde_json::json!({
        "properties": {
            "foo": {
                "type": ["integer", "string"]
            }
        }
    });

    assert_eq!(diff(lhs.clone(), rhs.clone()).unwrap(), Vec::new());
    assert_eq!(diff(rhs, lhs).unwrap(), Vec::new());
}

#[test]
fn correlated_object_any_of_types_are_not_collapsed() {
    let lhs = serde_json::json!({
        "anyOf": [
            {
                "properties": {
                    "foo": {"type": "integer"},
                    "bar": {"type": "string"}
                }
            },
            {
                "properties": {
                    "foo": {"type": "string"},
                    "bar": {"type": "integer"}
                }
            }
        ]
    });
    let rhs = serde_json::json!({
        "properties": {
            "foo": {"type": ["integer", "string"]},
            "bar": {"type": ["integer", "string"]}
        }
    });

    assert!(!diff(lhs, rhs).unwrap().is_empty());
}

#[test]
fn asymmetric_object_any_of_collapse_preserves_branch_diffs() {
    let pure_union = serde_json::json!({
        "anyOf": [
            {"properties": {"foo": {"type": "integer"}}},
            {"properties": {"foo": {"type": "string"}}}
        ]
    });
    let correlated_union = serde_json::json!({
        "anyOf": [
            {
                "properties": {
                    "foo": {"type": "integer"},
                    "bar": {"type": "string"}
                }
            },
            {
                "properties": {
                    "foo": {"type": "string"},
                    "bar": {"type": "integer"}
                }
            }
        ]
    });

    let added_bar = diff(pure_union.clone(), correlated_union.clone()).unwrap();
    assert!(
        added_bar.iter().any(|change| matches!(
            &change.change,
            ChangeKind::PropertyAdd { added, .. } if added == "bar"
        )),
        "expected branch-level bar additions, got {added_bar:?}"
    );
    assert!(
        added_bar.iter().all(|change| !matches!(
            &change.change,
            ChangeKind::PropertyRemove { removed, .. } if removed == "foo"
        )),
        "unexpected top-level foo removal from asymmetric collapse: {added_bar:?}"
    );

    let removed_bar = diff(correlated_union, pure_union).unwrap();
    assert!(
        removed_bar.iter().any(|change| matches!(
            &change.change,
            ChangeKind::PropertyRemove { removed, .. } if removed == "bar"
        )),
        "expected branch-level bar removals, got {removed_bar:?}"
    );
    assert!(
        removed_bar.iter().all(|change| !matches!(
            &change.change,
            ChangeKind::PropertyAdd { added, .. } if added == "foo"
        )),
        "unexpected top-level foo addition from asymmetric collapse: {removed_bar:?}"
    );
}
