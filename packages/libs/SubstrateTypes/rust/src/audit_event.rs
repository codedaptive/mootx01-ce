//! A single audit row: one mutation with its before and after state.
//! Cookbook §5.1 (G-Set CRDT).
//!
//! This type is separate from the G-Set audit log, which composes
//! `AuditEntry` (`gset/audit_entry.rs`; spec §5.3). The persistence-side `AuditEvent`
//! lives in PersistenceKit (`rust/src/audit_log.rs`) and is a different type.

use crate::hlc::HLC;
use crate::lattice_anchor::LatticeAnchor;
use crate::row::RowId;

/// One mutation of a row, with the bitmap and lattice state before and after.
#[derive(Debug, Clone)]
pub struct AuditEvent {
    /// Deterministic content-ID (SHA-256 over the wire fields incl. verb
    /// name, first 16 bytes). Set by `audit_gate::content_id`; gives
    /// federation idempotence.
    pub event_id: u128,
    /// Estate the mutation belongs to.
    pub estate_uuid: u128,
    /// Row the mutation applies to.
    pub row_id: RowId,
    /// Hybrid logical clock stamp of the mutation.
    pub hlc: HLC,
    /// Verb name, as a string.
    pub verb: String,
    /// Bitmap triple before the mutation; `None` when there was no prior state.
    pub before_bitmaps: Option<(i64, i64, i64)>,
    /// Bitmap triple after the mutation.
    pub after_bitmaps: (i64, i64, i64),
    /// Lattice anchor before the mutation; `None` when there was no prior state.
    pub before_lattice_anchor: Option<LatticeAnchor>,
    /// Lattice anchor after the mutation.
    pub after_lattice_anchor: LatticeAnchor,
    /// Actor that performed the mutation.
    pub actor: String,
    /// Human-readable reason for the mutation. Threaded from the verb call
    /// site (e.g. expunge_gated(reason:)) and persisted in the `reason`
    /// column of the audit table. None when the caller supplied no reason.
    pub reason: Option<String>,
}
