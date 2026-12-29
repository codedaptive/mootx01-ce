//! `ManifestJsonValue`: the JSON value the export-manifest codec reads and
//! writes. Its canonical writer is in `manifest_json_value_canonical_json`.

use std::collections::BTreeMap;

/// One JSON value of an export manifest. A number keeps its source text, so a
/// key the codec does not know is written back exactly as it was read. An
/// object's keys sit in a `BTreeMap`, whose `String` order is the order of
/// their UTF-8 bytes: the canonical key order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ManifestJsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<ManifestJsonValue>),
    Object(BTreeMap<String, ManifestJsonValue>),
}
