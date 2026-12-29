use serde_json::Value;

use super::write_canonical_json::write_canonical_json;

/// Return canonical JSON bytes for one arbitrary JSON value.
///
/// Object keys are sorted lexicographically at every depth. Arrays retain
/// their declared order because schema tuples and examples can be ordered.
pub fn canonical_json_bytes(value: &Value) -> Vec<u8> {
    let mut output = Vec::new();
    write_canonical_json(value, &mut output);
    output
}
