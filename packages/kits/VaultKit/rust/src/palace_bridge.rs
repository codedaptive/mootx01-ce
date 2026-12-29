//! PalaceBridge — direct MemPalace → substrate import, bypassing NoteIR.
//!
//! ImportReports must be byte-identical across ports for the same palace fixture.
//!
//! Reads the three MemPalace stores directly:
//!   1. `palace/chroma.sqlite3` — chromaDB drawers and closets.
//!   2. `tunnels.json` — explicit cross-wing tunnel records.
//!   3. `knowledge_graph.sqlite3` — KG entities and triples.
//!
//! ## Import guards
//!
//!   1. Tombstone protection — lineages withdrawn/erased are never resurrected.
//!   2. Content-idempotent dedup — unchanged active drawers are skipped.
//!   3. Sensitivity floor — existing tier is never lowered on re-import.
//!   4. Tunnel signature dedup — present tunnels are not recreated.
//!
//! ## Capture refusals
//!
//! Chroma rows use bounded `capture_batch` windows. A typed discipline refusal
//! rolls back the window, which is re-run as batches of one so every chroma row
//! still uses the batch writer. Refused updates count as skipped partial writes;
//! refused new lineages count as plain skips. KG entity captures classify typed
//! refusals the same way. Only committed frames advance write counts and chroma
//! progress; all other capture errors abort the import.
//!
//! ## KGFact temporal validity
//!
//! `KGFact` has no `valid_from` / `valid_to` / `confidence` stored fields.
//! When a KG triple carries those values, additional KGFacts are filed with
//! predicates `"temporal:valid_from"`, `"temporal:valid_to"`, and
//! `"temporal:confidence"`, anchored to the triple id.
//!
//! ## Time convention
//!
//! `now` is epoch-MILLISECONDS (from `wall_now`, epoch-millisecond instants), which is exactly what
//! every sink here — capture / capture_batch, add_kg_fact, and the diary receipt
//! — expects, so it is passed DIRECTLY. The palace's `filed_at` metadata is also
//! milliseconds (`iso8601_to_ms`), so an imported drawer's `event_time` flows
//! through with no unit conversion and the source's sub-second precision is kept.

mod added_by;
mod build_chroma_frame;
mod chroma_frame_inputs;
mod dedup_anchor;
mod estate_snapshot;
mod existing_drawer_state;
mod existing_exportability_by_lineage;
mod existing_sensitivity_by_lineage;
mod existing_tombstoned_lineage_ids;
mod existing_tunnel_signatures;
mod fallback_udc;
mod import_exportability;
mod import_kg_entity;
mod import_kg_triple;
mod import_palace;
mod import_tunnel_record;
mod kg_anchors;
mod kg_entity_row;
mod kg_triple_row;
mod kg_triple_signature;
mod legacy_kg_signatures;
mod matches_legacy_triple_id;
mod palace_bridge_type;
mod read_tunnel_records;
mod resolve_room;
mod sensitivity_from_label;
mod tunnel_record;
mod write_receipt;

pub(crate) use dedup_anchor::dedup_anchor;
pub use palace_bridge_type::PalaceBridge;

#[cfg(test)]
#[path = "palace_bridge_tests.rs"]
mod tests;
