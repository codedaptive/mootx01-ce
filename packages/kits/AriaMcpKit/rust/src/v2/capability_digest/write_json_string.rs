//! Writes one JSON string literal; `write_canonical_json` and
//! `canonical_capability_bytes` use it.

pub(super) fn write_json_string(value: &str, output: &mut Vec<u8>) {
    serde_json::to_writer(output, value).expect("writing JSON into Vec cannot fail");
}
