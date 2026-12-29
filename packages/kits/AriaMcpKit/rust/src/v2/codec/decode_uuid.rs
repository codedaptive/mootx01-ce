use uuid::Uuid;

use super::v2_decode_result::V2DecodeResult;
use super::v2_invalid_argument::V2InvalidArgument;

/// Accept only hyphenated UUID input (8-4-4-4-12 hexadecimal, either casing;
/// the shape is checked first because Rust's parser also takes other
/// spellings) and return its parsed value. `path` is the argument's JSONPath;
/// the message names the argument without the `$.` root. Rendering always
/// uses [`canonical_uuid`](fn@super::canonical_uuid).
pub fn decode_uuid(value: &str, path: &str) -> V2DecodeResult<Uuid> {
    let name = path.strip_prefix("$.").unwrap_or(path);
    let groups: Vec<&str> = value.split('-').collect();
    let valid_shape = matches!(groups.as_slice(), [a, b, c, d, e]
        if a.len() == 8 && b.len() == 4 && c.len() == 4 && d.len() == 4 && e.len() == 12)
        && value.bytes().all(|byte| byte == b'-' || byte.is_ascii_hexdigit());
    valid_shape
        .then(|| Uuid::parse_str(value).ok())
        .flatten()
        .ok_or_else(|| {
            V2InvalidArgument::new(path, format!("Argument '{name}' must be a UUID."))
                .correction("Provide a valid UUID; accepted input casing is normalized on output.")
        })
}
