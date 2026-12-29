//! The receive entry point for derivation bytes another device wrote: a
//! result envelope (`derivation_results.envelope`), an artifact a receiver
//! reads, or a JSON body carried inside a received `coverage.reason`. Every
//! refusal is an ordinary `serde_json::Error`, so each receive site rejects
//! bytes that do not decode through its own path (GENIUSLOCUSKIT_SPEC §
//! Transferred derivations and local acceptance). Rules 1 to 6 run on the raw
//! bytes, then the typed decode runs:
//!
//! 1. **Every escape is valid.** serde_json refuses a bad escape letter
//!    anywhere, but skips an unpaired surrogate in an ignored value while
//!    refusing one in a `serde_json::Value` (the fact read). So every
//!    string, key or value, may hold only `\"`, `\\`, `\/`, `\b`, `\f`, `\n`,
//!    `\r`, `\t`, or `\u` with four hex digits, and a surrogate escape must be
//!    a high one followed by a low one.
//! 2. **No confusable scalar in any key.** Canonically equivalent strings compare
//!    equal, so `"work\u{212A}ey"` (Kelvin sign) matches the field `workKey` under
//!    that comparison, where serde ignores it. A key holding one of
//!    `CONFUSABLE_KEY_SCALARS` after unescaping is refused at any position.
//! 3. **No non-ASCII key at a dictionary position.** A collapsing decode keeps
//!    one of two canonically equivalent keys (precomposed and decomposed `é`),
//!    where a map here keeps both. A key holding a char above U+007F is refused
//!    inside an object at a position `dictionary_positions` lists for the
//!    document; every other object keeps exact-scalar keys, so a non-ASCII key
//!    in a struct position (the fixture's `é` controls) passes.
//! 4. **Identifier and integer values.** At a position `identifier_positions`
//!    lists, the value must be a string that is ASCII after unescaping. Ids are
//!    compared as bytes here, so a non-ASCII look-alike (a Kelvin-sign `K`) must
//!    be refused. At a position `integer_positions` lists, the value must be an
//!    integer literal with no fraction and no exponent: this port reads fact
//!    integers from a `serde_json::Value` with `as_i64`, where a float, a
//!    string, `-0` or an out-of-range literal reads as no integer. Any other
//!    JSON kind at either position is refused too. An integer position takes
//!    only an i64 literal with no leading zero and no `-0`, so a 19-digit
//!    bitmap inside the range passes.
//! 5. **Text and number values.** At a position `text_positions` lists the value
//!    must be a string, and at a position `number_positions` lists it must be a
//!    number literal; any other JSON kind, null included, is refused. Facts are
//!    read from a `serde_json::Value`, where a non-string text field would read
//!    as "" and a non-number `filedAt` as 0.
//! 6. **No repeated key.** serde_json keeps a repeated key's last value and a
//!    first-wins decoder keeps its first, wherever the decode does not refuse a
//!    repeat itself (a map, a `serde_json::Value`, a key the type does not name),
//!    so bytes in which any object names a key twice are refused. The scan is
//!    FactExtractionKit's `json_has_duplicate_keys`: keys are unescaped and compared as exact
//!    `String`s, so `"\u0061"` and `"a"` are one key. A key the scan cannot
//!    decode refuses the bytes too.
//! 7. The typed decode, `serde_json::from_slice`.
//!
//! serde_json already refuses a leading byte-order mark, UTF-16 or UTF-32 text
//! and a comma before `}` or `]`, so this port needs no rule for them. No
//! Unicode tables: ASCII strings are their own normal form, and the three
//! confusable scalars are named, not derived.

mod check;
mod confusable_key_scalars;
mod container;
mod dictionary_positions;
mod document;
mod from_slice;
mod identifier_positions;
mod integer_positions;
mod json_tokens;
mod number_positions;
mod position;
mod position_fields;
mod received_document;
mod step;
mod structural_refusal;
mod text_positions;

pub(crate) use check::check;
pub(crate) use confusable_key_scalars::CONFUSABLE_KEY_SCALARS;
pub(crate) use dictionary_positions::dictionary_positions;
pub(crate) use document::Document;
pub(crate) use from_slice::from_slice;
pub(crate) use identifier_positions::identifier_positions;
pub(crate) use integer_positions::integer_positions;
pub(crate) use number_positions::number_positions;
pub(crate) use received_document::ReceivedDocument;
pub(crate) use step::Step;
pub(crate) use text_positions::text_positions;

/// The positions of every received document are complete. Each received
/// struct, nested types included, is
/// destructured with every field named and its type pinned (enums included),
/// so a field added to a received type stops this module compiling until it is
/// named here. Naming it classifies it: a map, an identifier, an integer, text
/// or a real number (a bool is none of these and is not scanned). The
/// classified paths must equal `dictionary_positions`, `identifier_positions`,
/// `integer_positions`, `text_positions` and `number_positions`. The one
/// nullable text slot (the routing body's element 0) is recorded apart and is
/// on no list.
#[cfg(test)]
mod received_document_position_tests;

/// The `fdc-score.v2` artifact. The shared fixture `P10-fdc-score-artifact.json`
/// holds one artifact in the canonical encoding: `LatticeScoreResult` serializes
/// its fields under the `ID` spellings (`packageID`, `coveredLabelIDs`), and every
/// `rawScore` is in the shared number form. Its scores are integral (`1`) and
/// below 1e-4 (`1e-05`), the forms serde_json would print as `1.0` and
/// `0.00001`. It decodes through the entry point and re-encodes to the same
/// bytes, which the artifact check requires
/// (`canonical_data_swift_numbers(&score) == bytes`). `P10-fdc-score-numbers.json`
/// pins the number form value by value.
#[cfg(test)]
mod fdc_score_artifact_tests;
