//! Received fact field lists and position builders the position lists share.

use super::Step;

/// The identifier fields of a received fact, as wire keys: ids, digests,
/// extractor and schema names. Its text fields (`subject`, `predicate`,
/// `object`, `evidenceQuote`, `searchProjection`) are not identifiers.
pub(super) const FACT_IDENTIFIERS: [&str; 11] = ["id", "sourceDrawerID", "sourceDigest", "addedBy", "foreignSourceKey",
    "foreignRecordID", "extractorProviderID", "extractorModelID", "extractorModelVersion", "extractionSchemaVersion",
    "searchProjectionVersion"];

/// The text fields of a received fact, as wire keys: free text a receiver
/// compares as bytes, never as an identifier.
pub(super) const FACT_TEXTS: [&str; 5] = ["subject", "predicate", "object", "evidenceQuote", "searchProjection"];

/// The integer fields of a received fact, as wire keys. `filedAt` is a real
/// number (reference-date seconds), not an integer: a number position.
pub(super) const FACT_INTEGERS: [&str; 8] = ["evidenceStart", "evidenceEnd", "evidenceStartUTF8Byte", "evidenceEndUTF8Byte",
    "adjectiveBitmap", "operationalBitmap", "provenanceBitmap", "templateBitmap"];

/// One position per field, each `prefix` followed by the field's key.
pub(super) fn under(prefix: &[Step], fields: &[&'static str]) -> Vec<Vec<Step>> {
    fields.iter().map(|field| [prefix, &[Step::Key(field)]].concat()).collect()
}

/// The `start` and `end` of every range in a `DerivationCoverage` at `at`.
pub(super) fn coverage_ranges(at: &[Step]) -> Vec<Vec<Step>> {
    use Step::{AnyIndex, AnyKey, Key};
    [under(&[at, &[Key("coveredRangesByShape"), AnyKey, AnyIndex]].concat(), &["start", "end"]),
        under(&[at, &[Key("omittedRanges"), AnyIndex]].concat(), &["start", "end"])].concat()
}
