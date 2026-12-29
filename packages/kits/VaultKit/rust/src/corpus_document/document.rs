//! `CorpusDocument` and its impl; named `document.rs`, not `corpus_document.rs`, so the folder module does not repeat its own name (clippy `module_inception`).

use serde::{Deserialize, Serialize};

use super::current_format_version::CURRENT_FORMAT_VERSION;
use super::sort_keys::sort_keys;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;

/// The versioned canonical envelope around a corpus of `NoteIR` entries.
///
/// `{ formatVersion, name, notes }` — nothing else. The envelope is the
/// unit of mass data movement: exporters produce
/// one, importers consume one, and `formatVersion` is the explicit
/// compatibility gate between producers and consumers built years apart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorpusDocument {
    /// The document's declared format version. Always
    /// `CURRENT_FORMAT_VERSION` for documents this build produces.
    /// Decode-side validation lives in [`CorpusDocument::decode`] —
    /// construct documents via [`CorpusDocument::new`] and decode via
    /// `decode`, never via raw `serde_json::from_str` (which would
    /// bypass the strict version gate).
    #[serde(rename = "formatVersion")]
    pub format_version: i64,

    /// Human-readable corpus name — typically the estate or vault name
    /// the corpus was produced from. Identification only; carries no
    /// routing semantics.
    pub name: String,

    /// The corpus content, in producer order.
    pub notes: Vec<NoteIR>,
}

impl CorpusDocument {
    /// Construct a document at the current format version.
    pub fn new(name: impl Into<String>, notes: Vec<NoteIR>) -> Self {
        Self { format_version: CURRENT_FORMAT_VERSION, name: name.into(), notes }
    }

    /// Encode to the canonical interchange bytes (see the canonical-form
    /// contract in the `corpus_document` module header). Deterministic: the same document
    /// always yields the same bytes, in both ports.
    pub fn canonical_json(&self) -> Result<String, VaultKitError> {
        // Two-step: struct → Value, then sort_keys, then to_string. The
        // explicit sort is needed because `preserve_order` may be active
        // (see `sort_keys`).
        let value = serde_json::to_value(self)
            .map_err(|e| VaultKitError::Serialization(e.to_string()))?;
        let sorted = sort_keys(value);
        serde_json::to_string(&sorted).map_err(|e| VaultKitError::Serialization(e.to_string()))
    }

    /// Strict versioned decode: `formatVersion` is read FIRST and an
    /// unknown value returns `VaultKitError::UnsupportedFormatVersion`
    /// before any note is parsed — never silent best-effort decoding of
    /// a shape this build does not know.
    pub fn decode(json: &str) -> Result<Self, VaultKitError> {
        // Version probe: deserializes ONLY the version field; serde skips
        // the remaining tokens (including `notes`) without shaping them,
        // so a future-versioned document with notes this build cannot
        // parse still reports the version error, not a shape error.
        #[derive(Deserialize)]
        struct VersionProbe {
            #[serde(rename = "formatVersion")]
            format_version: i64,
        }
        let probe: VersionProbe = serde_json::from_str(json)
            .map_err(|e| VaultKitError::Serialization(e.to_string()))?;
        if probe.format_version != CURRENT_FORMAT_VERSION {
            return Err(VaultKitError::UnsupportedFormatVersion(probe.format_version));
        }
        serde_json::from_str(json).map_err(|e| VaultKitError::Serialization(e.to_string()))
    }
}
