//! `ManifestJsonValue::MAXIMUM_DEPTH`: how deep `ManifestJsonValue::parse` nests.

use crate::manifest_json_value::ManifestJsonValue;

impl ManifestJsonValue {
    /// The deepest nesting `parse` accepts: arrays and objects nested more
    /// than this many levels, the root counted, are refused. The parser and
    /// everything that walks a value (`canonical_json`, `==`, drop) recurse
    /// once per level, so an unbounded depth could overflow a thread's stack.
    /// 127 is Swift's `ManifestJSONValue.maximumDepth`, and also the deepest
    /// serde_json accepts with its default recursion limit of 128.
    pub(crate) const MAXIMUM_DEPTH: usize = 127;
}
