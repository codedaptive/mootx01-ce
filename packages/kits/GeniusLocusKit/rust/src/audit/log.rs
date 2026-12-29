// audit/log.rs — Unified audit log primitives.
//
// Every byte the content hash covers is wire format, pinned by the
// conformance vectors. Changing an encoding changes entry ids.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────

mod audit_tier;
mod entry_uuid;
mod sha256;
mod unified_audit_entry;
mod unified_audit_log;
mod unified_audit_value;
mod unified_audit_verb;

pub use audit_tier::AuditTier;
pub use entry_uuid::EntryUUID;
pub use sha256::sha256;
pub use unified_audit_entry::UnifiedAuditEntry;
pub use unified_audit_log::UnifiedAuditLog;
pub use unified_audit_value::UnifiedAuditValue;
pub use unified_audit_verb::UnifiedAuditVerb;
