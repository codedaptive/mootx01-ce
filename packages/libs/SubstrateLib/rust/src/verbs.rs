// verbs.rs
//
// The nine substrate verbs per cookbook § 10.

// RowState is defined in substrate-types and re-exported here (via
// `crate::row_state`) so callers can import it from `crate::verbs`.
pub use crate::row_state::RowState;

// NounType and LatticeAnchor are defined in substrate-types and re-exported
// here so callers can import them from `crate::verbs`.
pub use substrate_types::{LatticeAnchor, NounType};

// ============================================================
// Row layout (NounType + LatticeAnchor live in substrate-types)
// ============================================================

// RowId and Row are defined in substrate-types and re-exported here so
// callers can import them from `crate::verbs`.
pub use substrate_types::row::{Row, RowId};

// ============================================================
// Errors
// ============================================================

mod substrate_error;
pub use substrate_error::SubstrateError;

// ============================================================
// Audit event
// ============================================================

// AuditEvent is defined in substrate-types and re-exported here so
// callers can import it from `crate::verbs`.
pub use substrate_types::audit_event::AuditEvent;

// ============================================================
// Mutation kinds
// ============================================================

mod mutation_kind;
pub use mutation_kind::MutationKind;

// ============================================================
// MutationKind/withdraw verb-edge table (§ 10; SPEC § 5.2)
// ============================================================

mod can_transition;
pub use can_transition::can_transition;

// ============================================================
// Substrate
// ============================================================

mod substrate;
pub use substrate::Substrate;

// Helpers

mod is_legal_row_state;
mod set_state_field;
