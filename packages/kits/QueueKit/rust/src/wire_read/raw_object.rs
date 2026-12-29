// RawObject: a JSON object's members as raw text, the first of duplicate keys kept.

use serde_json::value::RawValue;

/// A JSON object's members as raw text, the first of duplicate keys kept.
/// Each key is decoded (so a lone surrogate in a key is refused); each value
/// is parsed only when read.
pub(crate) struct RawObject(pub(super) Vec<(String, Box<RawValue>)>);
