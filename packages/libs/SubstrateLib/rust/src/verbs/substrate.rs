use std::collections::HashMap;

use substrate_types::hlc::HLC;
use substrate_types::{MatrixF, MatrixO, MatrixT};
use substrate_types::row::{Row, RowId};
use substrate_types::audit_event::AuditEvent;

mod substrate_impl;

/// In-memory substrate. Production code persists to SQLite +
/// bit-slice tensor; this reference stays in memory for testability.
pub struct Substrate {
    pub estate_uuid: u128,
    pub rows: HashMap<RowId, Row>,
    pub audit_events: Vec<AuditEvent>,
    pub hlc: HLC,
    pub row_count_active: i64,
    /// Field-presence matrix (cookbook § 6.1).
    pub matrix_f: MatrixF,
    /// Co-occurrence matrix (cookbook § 6.3).
    pub matrix_o: MatrixO,
    /// Temporal-causality matrix (cookbook § 6.4). Declared but not
    /// mutated by verbs.
    pub matrix_t: MatrixT,
    /// Sequence counter for the deterministic RowId allocator. The id is the
    /// estate's high 64 bits followed by this counter, so the same verb
    /// sequence yields the same ids. Only a successful `capture` consumes a
    /// value (`propose`, `learn` and `associate` route through it); a failed
    /// capture (a precondition error or a clock refusal), `mutate` and
    /// `withdraw` consume none. Both ports must allocate
    /// the same ids for the same verb sequence; the Set B vectors in
    /// tests/verbs_parity_vectors.rs and Tests/SubstrateLibTests/VerbsParityVectorTests.swift
    /// pin the sequence.
    next_row_seq: u64,
}
