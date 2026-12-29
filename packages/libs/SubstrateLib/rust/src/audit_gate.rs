// audit_gate.rs
//
// The single write gate plus the vocabulary validator that arms it.
// The content ID and gate decisions must stay byte- and branch-identical across
// the two ports (I-7, I-11). Each port pins one content-ID vector; the ports share no vector files.
//
// `admit` assigns `event_id: cid` to the `AuditEvent` (substrate-types,
// `event_id: u128`) and returns `Result<AuditEvent, GateViolation>`.

// MARK: - Field slots

mod column;
pub use column::Column;
mod field_slot;
pub use field_slot::FieldSlot;

// MARK: - Vocabulary

mod basis;
pub use basis::basis;
mod vocabulary;
pub use vocabulary::{freeze, Vocabulary};
mod vocabulary_error;
pub use vocabulary_error::VocabularyError;
mod audit_values;

// MARK: - Write request / result

mod field_write;
pub use field_write::FieldWrite;
mod gate_violation;
pub use gate_violation::GateViolation;

// MARK: - The gate

mod recorded_event_names;
pub use recorded_event_names::recorded_event_names;
mod admit;
pub use admit::admit;
mod content_id;
pub use content_id::content_id;

#[cfg(test)]
mod shared_vector_hex;
#[cfg(test)]
pub use shared_vector_hex::SHARED_VECTOR_HEX;

#[cfg(test)]
mod audit_gate_tests;
