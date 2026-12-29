// codechi:test zit
use crate::manifest_json_value::ManifestJsonValue;
use crate::VaultKitError;

fn nested_arrays(depth: usize) -> String {
    format!("{}0{}", "[".repeat(depth), "]".repeat(depth))
}

fn nested_objects(depth: usize) -> String {
    format!("{}0{}", r#"{"k":"#.repeat(depth), "}".repeat(depth))
}

fn assert_refused(input: &str) {
    match ManifestJsonValue::parse(input.as_bytes()) {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "The export manifest is not valid JSON"),
        other => panic!("expected the invalid-JSON error, got {other:?}"),
    }
}

#[test]
fn depth_127_with_the_root_counted_is_accepted() {
    assert!(ManifestJsonValue::parse(nested_arrays(127).as_bytes()).is_ok());
    assert!(ManifestJsonValue::parse(nested_objects(127).as_bytes()).is_ok());
}

#[test]
fn depth_128_is_refused() {
    assert_refused(&nested_arrays(128));
    assert_refused(&nested_objects(128));
}

#[test]
fn very_deep_input_is_refused_without_overflowing_the_stack() {
    assert_refused(&"[".repeat(100_000));
    assert_refused(&nested_arrays(100_000));
}
