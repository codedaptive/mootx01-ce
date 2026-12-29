//! Validates row state transitions against cookbook §9.2 via
//! `substrate_lib::row_state`, the single canonical implementation of the
//! row-state finite-state automaton (mandate M1). SubstrateLib owns the
//! cookbook § 9 lifecycle transition table; LocusKit consumes it.
//!
//! This validator delegates to SubstrateLib's transition map per cookbook
//! §9.2. Revive paths (`withdrawn/expired → active`) are legal here;
//! lineage-conflict checks above this validator may block them for other
//! reasons. `accepted → tombstoned` (S-3) remains forbidden.
//!
//! Pure function: no I/O, no side effects. No production path calls it:
//! `DrawerStore::mutate_state` admits the transition through
//! `substrate_lib::audit_gate::admit`, which runs the same automaton before any
//! storage write, so an illegal transition surfaces as a returned error and zero
//! rows change. S-3 (cookbook §9.5: Accepted MUST NOT transition to Tombstoned)
//! is enforced by the cookbook § 9 lifecycle transition table omitting the entry.

// Substrate math is not reimplemented here. SimHash, Hamming distance,
// OR-reduce, Fingerprint256 ops, HammingNN top-K, HLC tick, MatrixDecay, the
// audit-log fold, Bradley-Terry, NMF, FFT, eigenvalue centrality and every
// other substrate primitive live in substrate-types, substrate-kernel or
// substrate-ml, and are conformance-gated. The write gate, `audit_gate::admit`,
// lives in substrate-lib (`substrate_lib::audit_gate`). See
// docs/engineering/HARNESS_REFERENCE.md and
// packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.

mod validate;
mod validate_with_fields;
#[cfg(test)]
mod tests;

pub use self::validate::validate;
pub use self::validate_with_fields::validate_with_fields;
