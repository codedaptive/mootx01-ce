// config_json.rs — the readability rule for `config.json`, Rust port.
//
// A copy of the rule the FactExtractionKit readers apply before they decode a
// settings or manifest file: `JSON_MAXIMUM_NESTING`, the `JSON_NUMBER_*` bounds,
// `json_is_well_formed` and `json_has_duplicate_keys` in
// packages/kits/FactExtractionKit/rust/src/fact_router.rs. The Swift twin is
// `ConfigJSONText` (Sources/MootProductIdentity/ConfigJSONText.swift, with
// ConfigJSONText+NumberWithinBounds.swift, +WellFormed.swift and +HasDuplicate.swift
// beside it), and the two ports give the same verdict on the inputs the vectors and
// the `NUMBER_*` sweeps cover. Here `is_well_formed` (with `number_within_bounds`)
// and `has_duplicate_keys` sit in their own files under config_json/.
//
// This package cannot depend on FactExtractionKit, which depends on it, so the
// rule is copied here rather than imported. The shipped rule lives in
// FactExtractionKit in both ports (Swift FactJSONKeys, Rust json_is_well_formed).
// This library holds two copies of it: the Swift ConfigJSONText and this Rust module.
// No test detects drift from the shipped rule: nothing fails when it changes. A
// change to the shipped rule must be carried into both copies here by hand, in the
// same commit.
//
// The settings readers and writers in `settings` are the only callers in this
// crate. Text this rule refuses is read as the defaults, and is never written over.

/// The deepest container nesting a readable file may use, counting the root
/// object: a file may nest 64 containers deep, and no deeper. serde_json refuses
/// nesting past 128 and Foundation reads deeper, so the two parsers would
/// disagree above this bound. Mirrors `JSON_MAXIMUM_NESTING`; Swift twin:
/// `ConfigJSONText.maximumNesting`.
pub(crate) const MAXIMUM_NESTING: usize = 64;

/// The most significant digits a number literal may carry: every digit from the
/// first nonzero one, across the integer and the fraction. Mirrors
/// `JSON_NUMBER_DIGITS`; the Swift twin carries the same bound.
pub(crate) const NUMBER_DIGITS: usize = 17;

/// The most digit characters, integer and fraction together, a number literal
/// may carry. Leading zeros count toward it; the sign and the decimal point do not.
/// Foundation refuses a long run of leading fraction zeros (`0.000…1`) that
/// serde_json reads. Mirrors `JSON_NUMBER_LENGTH`; the Swift twin carries the same
/// bound.
pub(crate) const NUMBER_LENGTH: usize = 24;

/// The largest exponent a number literal may carry, read as the effective decimal
/// exponent (the power of ten of the first nonzero digit) either way. Inside all
/// the `NUMBER_*` bounds both parsers give the same accept or refuse verdict on
/// every literal measured in generated sweeps of a few hundred thousand literals.
/// Foundation's `JSONSerialization` still misrounds some accepted literals of 19
/// or more digits, and the Swift twin reads numbers through `JSONSerialization`,
/// not `JSONDecoder`. Mirrors `JSON_NUMBER_EXPONENT`.
pub(crate) const NUMBER_EXPONENT: i64 = 300;

/// The most characters, sign included, an exponent may be written in. Foundation
/// refuses `1e+0300`, which serde_json reads. A literal with an exponent carries
/// at most `NUMBER_DIGITS` digit characters, past which Foundation refuses some
/// literals serde_json reads, and a zero may not carry an exponent (`0e1`): Swift's
/// Foundation refuses some forms of a zero with an exponent that serde_json
/// reads as 0. Mirrors `JSON_NUMBER_EXPONENT_CHARACTERS`.
pub(crate) const NUMBER_EXPONENT_CHARACTERS: usize = 4;

mod has_duplicate_keys;
mod is_well_formed;

pub(crate) use has_duplicate_keys::has_duplicate_keys;
pub(crate) use is_well_formed::is_well_formed;

/// Whether `bytes` is readable settings text: well-formed under `is_well_formed`
/// and free of a repeated key under `has_duplicate_keys`. It is about the text,
/// not the shape, so an array is readable, while empty and whitespace-only text
/// is not. Swift twin: `ConfigJSONText.readable`.
pub(crate) fn is_readable(bytes: &[u8]) -> bool {
    is_well_formed(bytes) && !has_duplicate_keys(bytes)
}

#[cfg(test)]
#[path = "config_json_tests.rs"]
mod tests;
