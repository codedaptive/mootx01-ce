use super::*;

// Packed bitmap layout constants. They mirror the accessor decoders on `Drawer` exactly and are
// module-private: they are the evaluator's translation table, not part of the public surface.
// A schema bump (`bitmap_layout_version`) moves them in lock-step with the per-axis accessors.

// Adjective bitmap (Drawer::adjective_bitmap, cookbook §2.3). Each axis is a 6-bit field, per I-15.
pub(super) const ADJ_STATE_MASK: i64 = 0x3F; // bits 0–5
pub(super) const ADJ_STATE_SHIFT: i32 = 0;
pub(super) const ADJ_SENS_MASK: i64 = 0x3F << 6; // 0xFC0,    bits 6–11
pub(super) const ADJ_SENS_SHIFT: i32 = 6;
pub(super) const ADJ_EXPORT_MASK: i64 = 0x3F << 12; // 0x3F000,  bits 12–17
pub(super) const ADJ_EXPORT_SHIFT: i32 = 12;
pub(super) const ADJ_TRUST_MASK: i64 = 0x3F << 18; // 0xFC0000, bits 18–23
pub(super) const ADJ_TRUST_SHIFT: i32 = 18;

// The declared state raws per cluster (cookbook §2.3) are the shared set in
// `declared_state_raws`: Cluster A (raws 0–3), Cluster B (16–19), Cluster C (32).
// Tombstone 33 is also cluster C, but `evaluate_bitmap_tier` excludes it before
// any filter runs. A cluster filter admits only the declared raws. Matching the
// cluster number `(state >> 4) & 0x3` instead would also admit the undeclared
// raws 4–15 (cluster A), 20–31 (cluster B) and 34–63 (cluster C and above),
// which the typed decoder reads as `.rejected` (LOCUSKIT_SPEC § B-8c).
pub(super) const STATE_TOMBSTONE: i64 = 33; // State::Tombstoned per cookbook §2.3

/// The state raw of a row: adjective bits 0–5, the value the typed decoder reads.
pub(super) fn state_raw_of(adj: i64) -> i64 {
    shift_extract(adj, ADJ_STATE_SHIFT, ADJ_STATE_MASK)
}

// Trust threshold (§ 6.4): `trust < 4` is trustworthy.
// Cookbook §2.3 trust raws 0–6 are contiguous.
pub(super) const TRUST_THRESHOLD: i64 = 4;

// Provenance bitmap (Drawer::provenance, cookbook §2.5 v0.6). Each axis is a 6-bit field.
pub(super) const PROV_SOURCE_MASK: i64 = 0x3F; // bits 0–5
pub(super) const PROV_SOURCE_SHIFT: i32 = 0;
pub(super) const PROV_CHANNEL_MASK: i64 = 0xFC0; // bits 6–11
pub(super) const PROV_CHANNEL_SHIFT: i32 = 6;
pub(super) const PROV_CONFIRM_MASK: i64 = 0xFC0000; // bits 18–23
pub(super) const PROV_CONFIRM_SHIFT: i32 = 18;
pub(super) const PROV_CONFIDENCE_MASK: i64 = 0x3F000000; // bits 24–29
pub(super) const PROV_CONFIDENCE_SHIFT: i32 = 24;
// Confirmation threshold for `UserConfirmed` (cookbook §9.4):
// confirmation >= UserConfirmed (raw 1 per cookbook §2.5). Filters out
// Unconfirmed=0 only; passes User/Automated/Peer/Actuator confirmed.
pub(super) const PROV_USER_CONFIRMED: i64 = 1;

// Operational bitmap (Drawer::operational_bitmap, cookbook §2.4 v0.6). Each axis is a 6-bit field.
pub(super) const OP_CHANNEL_MASK: i64 = 0x3F; // bits 0–5
pub(super) const OP_CHANNEL_SHIFT: i32 = 0;
pub(super) const OP_CONTENT_KIND_MASK: i64 = 0xFC0; // bits 6–11
pub(super) const OP_CONTENT_KIND_SHIFT: i32 = 6;
