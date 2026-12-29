use crate::note_ir::{FactIR, NoteIR, OccurredAt, SourceRef, WikiLink};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The recoverable record of a `NoteIR`'s fields that MemPalace's `add_drawer`
/// native argument surface cannot carry. Serialized into the drawer content as
/// a fenced, versioned, canonical-JSON block. The serde keys below are fixed
/// for cross-language conformance; do not rename them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PalaceEnvelopePayload {
    /// `NoteIR.stable_source_key` — the idempotency key (redundant with the
    /// native `source_file` arg, carried so re-import is exact).
    #[serde(rename = "stableSourceKey")]
    pub stable_source_key: String,

    /// `NoteIR.frontmatter` — the flat provenance/anchor map.
    pub frontmatter: HashMap<String, String>,

    /// `NoteIR.links` — wikilinks (MemPalace has no wikilink concept).
    pub links: Vec<WikiLink>,

    /// `NoteIR.tags` — `#tags` (no native tag arg).
    pub tags: Vec<String>,

    /// `NoteIR.original_path` — the joined hierarchy back-compat view.
    #[serde(rename = "originalPath")]
    pub original_path: String,

    /// `NoteIR.origin_date` — when the content occurred.
    #[serde(rename = "originDate", default, skip_serializing_if = "Option::is_none")]
    pub origin_date: Option<OccurredAt>,

    /// `NoteIR.source` — an attachment ref.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceRef>,

    /// `NoteIR.moot_id` — the substrate lineage UUID. Serialized uppercase to
    /// match the cross-port casing, via the shared
    /// note_ir serializer. Decodes as `NoteIR.moot_id` does (S-574): a
    /// hyphenated UUID in either case; the simple, braced and urn forms fail
    /// the decode; an absent key or `null` is `None`.
    #[serde(
        rename = "mootID",
        default,
        deserialize_with = "crate::deserialize_moot_id::deserialize_moot_id",
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::note_ir::serialize_uuid_uppercase_pub"
    )]
    pub moot_id: Option<uuid::Uuid>,

    /// `NoteIR.facts` — KG facts (ride the envelope, never dropped).
    pub facts: Vec<FactIR>,

    /// `NoteIR.path_components` — the full ordered hierarchy.
    #[serde(rename = "pathComponents")]
    pub path_components: Vec<String>,

    /// `NoteIR.scope` — the source-tool scoping-id namespace. `BTreeMap` so
    /// serialization is deterministic.
    pub scope: std::collections::BTreeMap<String, String>,

    /// `NoteIR.kind` — the entry discriminator.
    pub kind: String,
}

impl PalaceEnvelopePayload {
    /// Build the payload from a `NoteIR`, copying every field the native
    /// `add_drawer` arg surface cannot carry (plus the redundant
    /// `stable_source_key`/`path_components` for a self-sufficient record).
    pub fn from_note(note: &NoteIR) -> Self {
        Self {
            stable_source_key: note.stable_source_key.clone(),
            frontmatter: note.frontmatter.clone(),
            links: note.links.clone(),
            tags: note.tags.clone(),
            original_path: note.original_path.clone(),
            origin_date: note.origin_date.clone(),
            source: note.source.clone(),
            moot_id: note.moot_id,
            facts: note.facts.clone(),
            path_components: note.path_components.clone(),
            scope: note.scope.clone(),
            kind: note.kind.clone(),
        }
    }
}
