//! `ReceivedCanonicalFacts`: the `canonical-facts-v1` artifact as a receiver reads it.

use crate::derivations::received_json;
use fact_extraction_kit::CanonicalFactValue;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The `canonical-facts-v1` artifact as a receiver reads it. A received type:
/// a field added here, or to `CanonicalFactValue` or its nested types, is
/// classified in `received_json` (`dictionary_positions`, `identifier_positions`,
/// `integer_positions`, `text_positions`, `number_positions`).
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct ReceivedCanonicalFacts {
    pub(super) facts: Vec<serde_json::Value>, pub(super) canonical_values: BTreeMap<String, CanonicalFactValue>,
}
impl received_json::ReceivedDocument for ReceivedCanonicalFacts {
    const DOCUMENT: received_json::Document = received_json::Document::CanonicalFacts;
}
/// Every field of a decoded `ReceivedCanonicalFacts`, named, for the
/// position completeness test (`received_json`): a field added to the struct
/// stops it compiling until the test names it.
#[cfg(test)]
pub(crate) fn received_canonical_facts_fields(bytes: &[u8]) -> (Vec<serde_json::Value>, BTreeMap<String, CanonicalFactValue>) {
    let ReceivedCanonicalFacts { facts, canonical_values } = received_json::from_slice(bytes).unwrap();
    (facts, canonical_values)
}
