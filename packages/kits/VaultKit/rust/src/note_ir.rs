//! NoteIR and companion types — the language-neutral IR boundary contract.
//!
//! `NoteIR` is the pivot of the whole bridge: every adapter maps vault
//! files ⇄ `NoteIR`, and `DrawerMapping` maps `NoteIR` ⇄ a substrate
//! `Drawer` (+ `.references` tunnels). Because it is the shared contract
//! for future adapters and producers in any language, its shape is
//! frozen-by-convention: flat, JSON-serializable (all fields are
//! primitive or collections of primitives), no language-specific types.
//!
//! `Block.kind` is an **open string vocabulary** rather than a closed enum
//! so an outliner adapter can introduce a new block kind without reshaping
//! `NoteIR`. The degenerate case — a single block whose `kind` is
//! `"markdown"` and whose `text` is the whole page — represents a flat page,
//! which is what the Obsidian adapter emits and consumes.

// ## Canonical JSON (cross-language conformance contract)
//
// All IR types serialize to fixed camelCase keys via explicit `rename`
// attributes where the Rust field name disagrees (notably `mootID`, which
// `rename_all = "camelCase"` would wrongly emit as `mootId`). Optional fields
// omit their key when `None`. The four full-fidelity fields decode with
// defaults when absent so JSON that predates them still parses. Deterministic
// key ORDER is the envelope's job: `CorpusDocument::canonical_json` applies a
// recursive `sort_keys` pass before serialization.

mod block;
mod block_impl;
mod default_kind;
mod fact_ir;
mod fact_ir_impl;
mod note;
mod note_impl;
mod occurred_at;
mod occurred_at_impl;
mod serialize_uuid_uppercase;
mod serialize_uuid_uppercase_pub;
mod source_ref;
mod source_ref_impl;
mod wiki_link;
mod wiki_link_impl;

pub use block::Block;
pub use fact_ir::FactIR;
pub use note::NoteIR;
pub use occurred_at::OccurredAt;
pub use serialize_uuid_uppercase_pub::serialize_uuid_uppercase_pub;
pub use source_ref::SourceRef;
pub use wiki_link::WikiLink;
