//! CorpusDocument — the versioned canonical interchange envelope.
//!
//! `CorpusDocument` is the versioned canonical JSON representation of a
//! corpus. The JSON is the payload, never a per-tool mapping DSL.
//! `Vec<NoteIR>` passed in memory has no version or identity; this envelope
//! gives a corpus both.
//!
//! ## Canonical form (cross-language conformance contract)
//!
//! Both ports must produce byte-identical bytes for the same document:
//!
//! - Object keys sorted ascending. Rust achieves this via an explicit
//!   recursive `sort_keys` pass on the `serde_json::Value` after
//!   `to_value`. The explicit sort is required because Cargo feature
//!   unification may activate `serde_json`'s `preserve_order` feature
//!   (GeniusLocusKit requests it), which switches `Value`'s map from
//!   `BTreeMap` to `IndexMap`. Sorting explicitly is independent of which map
//!   type backs `Value`.
//! - Compact output — `serde_json::to_string`, no insignificant whitespace.
//! - Forward slashes unescaped (serde_json never escapes them).
//! - Optional fields omit their key when `None`; the four full-fidelity
//!   `NoteIR` fields always serialize, even when empty.
//! - `mootID` serializes as the UPPERCASE hyphenated UUID string (see
//!   `note_ir::serialize_uuid_uppercase::serialize_uuid_uppercase`).
//!
//! The golden fixture `../Tests/VaultKitTests/Fixtures/corpus_document_v1.json`
//! is the executable form of this contract.

mod current_format_version;
mod document;
mod sort_keys;

pub use current_format_version::CURRENT_FORMAT_VERSION;
pub use document::CorpusDocument;
pub(crate) use sort_keys::sort_keys;
