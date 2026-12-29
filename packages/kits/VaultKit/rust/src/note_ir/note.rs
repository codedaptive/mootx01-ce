use serde::{Deserialize, Serialize};

use super::block::Block;
use super::default_kind::default_kind;
use super::fact_ir::FactIR;
use super::occurred_at::OccurredAt;
use super::serialize_uuid_uppercase::serialize_uuid_uppercase;
use super::source_ref::SourceRef;
use super::wiki_link::WikiLink;

/// The canonical intermediate representation of one note.
///
/// `NoteIR` is the pivot of the bridge: every adapter maps vault files
/// ⇄ `NoteIR`, and `DrawerMapping` maps `NoteIR` ⇄ a substrate `Drawer`
/// (+ `.references` tunnels). Its shape is frozen-by-convention — flat,
/// no language-specific boundary types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteIR {
    /// The stable identity of this note across re-imports. For the Obsidian
    /// adapter this is the vault-relative path without the `.md` extension.
    /// `DrawerMapping` uses this as the FNV-1a lineage fallback; `moot_id`
    /// frontmatter takes priority, and byte-identical active content skips
    /// supersession without writing.
    #[serde(rename = "stableSourceKey")]
    pub stable_source_key: String,

    /// Ordered body blocks. A single `"markdown"` block is a whole flat
    /// page — the V1 Obsidian shape.
    pub body: Vec<Block>,

    /// Parsed YAML frontmatter as a flat string map. Carries provenance,
    /// anchors, wing/room placement, and the origin date on export, and is
    /// the source of the same on import.
    pub frontmatter: std::collections::HashMap<String, String>,

    /// Parsed wikilinks. Become `.references` tunnels on import; are
    /// produced from `.references` tunnels on export.
    pub links: Vec<WikiLink>,

    /// Parsed `#tags` from the body.
    pub tags: Vec<String>,

    /// The note's folder path within the vault (vault-relative directory).
    /// Mirrors / is mirrored by the drawer's wing/room.
    #[serde(rename = "originalPath")]
    pub original_path: String,

    /// When the note's content occurred/was authored, when the frontmatter
    /// carried a `created:` or `date:` key.
    #[serde(rename = "originDate", default, skip_serializing_if = "Option::is_none")]
    pub origin_date: Option<OccurredAt>,

    /// Optional pointer to an external source artifact (attachment).
    /// `None` for plain notes; populated by producers that carry attachments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceRef>,

    /// The substrate lineage UUID from the `moot_id` frontmatter key.
    ///
    /// When present (populated by `ObsidianAdapter::to_ir` or set explicitly
    /// by `DrawerMapping::note_ir_from` on export), this UUID is used as the
    /// `lineage_id` for the capture frame on re-import — making the note's
    /// identity rename-safe. The FNV derivation from `stable_source_key` is
    /// the fallback when this is `None`.
    ///
    /// Decision B1: `moot_id` carries `drawer.lineage_id` (the STABLE UUID),
    /// not `drawer.id` (which the supersession cascade re-mints on every
    /// capture). This is the cross-language conformance anchor for identity.
    ///
    /// Serializes UPPERCASE-hyphenated (custom serializer) because the `uuid`
    /// crate's `Serialize` emits lowercase and canonical JSON byte-equality
    /// requires one casing. Decoding follows Swift's
    /// `decodeIfPresent(UUID.self)` (S-574): a hyphenated UUID in either case
    /// decodes; the simple, braced and urn forms fail the decode; an absent
    /// key or `null` is `None`.
    #[serde(
        rename = "mootID",
        default,
        deserialize_with = "crate::deserialize_moot_id::deserialize_moot_id",
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_uuid_uppercase"
    )]
    pub moot_id: Option<uuid::Uuid>,

    /// Subject / predicate / object assertions carried by this note.
    /// Empty for plain Markdown vaults (Obsidian emits none); populated
    /// by programmatic-tool adapters whose source has a graph layer.
    /// Full-fidelity field. Decodes to `[]` when the key is absent (JSON that
    /// predates the field).
    #[serde(default)]
    pub facts: Vec<FactIR>,

    /// The full source hierarchy as ordered components (ancestor → leaf),
    /// e.g. `["projects", "alpha", "notes"]`. `original_path` remains the
    /// joined back-compat view, but components are the authoritative
    /// representation — the substrate mapping may still flatten to the
    /// leaf, but the IR is not the lossy layer. Decodes to `[]` when absent.
    #[serde(rename = "pathComponents", default)]
    pub path_components: Vec<String>,

    /// Generic namespace map for source-tool scoping dimensions
    /// (e.g. per-user / per-agent / per-session ids). Key names are
    /// tool-defined — the IR deliberately does not hardcode any
    /// vocabulary. Empty for Obsidian. `BTreeMap` (not `HashMap`) so
    /// iteration — and therefore any serialization path — is
    /// deterministic by construction. Decodes to `{}` when absent.
    #[serde(default)]
    pub scope: std::collections::BTreeMap<String, String>,

    /// Discriminator distinguishing what this entry IS. Open string
    /// vocabulary (same rationale as `Block.kind`); well-known values
    /// are `"note"` (default), `"fact"`, and `"journal"`. Decodes to `"note"`
    /// when absent.
    #[serde(default = "default_kind")]
    pub kind: String,
}
