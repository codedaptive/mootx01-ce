// audit/mod.rs — Unified audit log module root.
//
// The content hash is byte-stable; `tests/audit_parity.rs` pins it.
//
// Cookbook references (engineering cookbook v0.36):
//   §5.1  G-Set CRDT semantics
//   §5.2  HLC total order
//   §5.3  Projection rules — last-writer-wins per field-path
//   §5.5  Reconstruction from audit log

pub(crate) mod draw_estate_audit_stamp;
pub mod log;
pub mod projection;
pub mod recovery;
pub mod verifier;
pub(crate) mod write_synthetic_audit_event;

pub use log::{
    sha256, AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue,
    UnifiedAuditVerb,
};
pub use verifier::{AuditChainReport, AuditChainVerifier};
pub use projection::{
    AuditProjectionFold, UnifiedProjection, UnifiedProjectionKey, UnifiedRowProjection,
};
pub use recovery::{AuditRecovery, AuditRecoveryDivergence, AuditRecoveryResult, RowMismatch};
