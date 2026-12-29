// lib.rs — substrate-lib crate root (orchestration layer).
//
// substrate-lib is the narrow orchestration layer over substrate-types /
// substrate-kernel / substrate-ml: the verb mechanics, the row-state
// automaton, and the audit write-gate.
//
// Pure types live in substrate-types, hot-path kernels in
// substrate-kernel, cold-path / ML algorithms in substrate-ml.
// `AuditEvent`, `RowState`, `RowVerb`, `NounType`, `LatticeAnchor`, `Row`,
// and `RowId` are defined in substrate-types; `verbs.rs` and `row_state.rs`
// re-export them so callers can import them from those modules.

#![allow(clippy::too_many_arguments)] // verb entry points take bitmaps, anchor and fingerprint as separate arguments, as the Swift verbs do

// === §8 Algorithms — the audit write-gate (consumes substrate-kernel
// bit_field/sha256 and substrate-types hlc) ===
pub mod audit_gate;

// === Merkle content-integrity hash pipeline ===
pub mod merkle_hash;

// === Keyed-commitment API for expunge provenance ===
pub mod keyed_commitment;

// === §9 Row-state automaton + §10 Verbs (the orchestration surface) ===
pub mod row_state;
pub mod verbs;

// === Self-report telemetry (IntellectusLib integration) ===
//
// Metric name constants and emit helpers for the substratelib.* namespace.
// Off-path cost: one AtomicBool::load(Acquire) + branch per call site when
// monitoring is disabled (the default). No StatSample constructed, no lock
// acquired, no allocation on the off-path.
pub mod substrate_lib_telemetry;
pub use substrate_lib_telemetry::metric;
