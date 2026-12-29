//! AuditLog trait: append-only audit log per
//! the PersistenceKit storage surface section 9 (Q7).
//!
//! AuditEvent is the flat Rust form of the audit record, with two simplifications:
//! bitmap triples are flat fields rather than tuples (Rust doesn't have named tuples),
//! and the LatticeAnchor type is stored as raw u64 codes since persistence-kit doesn't
//! import the lattice algebra (which lives in substrate-lib / locus-kit). The codes are
//! sufficient for round-trip; the lattice anchor decoder belongs with LocusKit's audit chain.

mod audit_event;
mod audit_log;

pub use audit_event::AuditEvent;
pub use audit_log::AuditLog;
