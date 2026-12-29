//! DrawerMapping — `NoteIR` ⇄ substrate `Drawer`/`Tunnel` over the GLK
//! and LocusKit **public** API only.
//!
//! This is the layer where the bridge meets the substrate. It never reaches
//! a substrate primitive, schema, or bitmap directly — it constructs
//! `CaptureFrame` / `TunnelCaptureFrame` values and issues them through the
//! `EstateCoordinator` verb surface (`capture`, `recall`, `recall_tunnels`)
//! and, for standalone tunnel capture, through the `Estate` that the
//! coordinator exposes via `estate_for`.
//!
//! ## Invariant I-5 (binding)
//!
//! `capture` rejects any frame with an empty `content`, `room`, `added_by`,
//! `embedding_model_id`, or `lattice_anchor.udc_code`. Import therefore
//! supplies all five non-empty on every drawer, or the note is skipped before
//! a malformed frame is ever emitted.
//!
//! ## FNV-1a 128-bit lineage_id — conformance anchor
//!
//! The `lineage_id` derivation in `DrawerMapping::lineage_id` is FNV-1a
//! 128-bit over the key's UTF-8 bytes, using the standard offset basis and
//! prime. No external dependency is needed. `tests/fnv_vector.rs` pins the
//! canonical vectors, so any change to the derivation fails there.
//!
//! FNV-1a 128-bit constants:
//!   offset basis: 0x6c62272e07bb0142_62b821756295c58d  (high, low)
//!   prime:        0x0000000001000000_000000000000013B  (high, low)

mod apply_note_post_capture;
mod build_node_name_map;
mod build_note_frame;
mod default_added_by;
mod default_impl;
mod discipline_violation_reason;
mod export;
mod export_projection;
mod exportability_from_label;
mod exportability_label;
mod import_note;
mod import_outcome;
mod imported_actor;
mod iso8601_to_ms;
mod lineage_id;
mod make_capture_frame;
mod mapping;
mod ms_to_iso8601;
mod new;
mod non_empty;
mod note_ir_from;
mod resolve_drawer_node_names;
mod sanitize_slug;
mod sensitivity_from_label;
mod sensitivity_label;
mod slug;
mod tunnel_signature;

pub(crate) use crate::drawer_id_by_lineage::drawer_id_by_lineage;
pub use default_added_by::DEFAULT_ADDED_BY;
pub use export_projection::ExportProjection;
pub use import_outcome::ImportOutcome;
pub use mapping::DrawerMapping;
pub use resolve_drawer_node_names::resolve_drawer_node_names;
pub(crate) use discipline_violation_reason::discipline_violation_reason;
pub(crate) use imported_actor::imported_actor;
pub(crate) use iso8601_to_ms::iso8601_to_ms;
pub(crate) use ms_to_iso8601::ms_to_iso8601;

// MARK: - Tests

#[cfg(test)]
#[path = "drawer_mapping_tests.rs"]
mod tests;
