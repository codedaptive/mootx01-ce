//! Reanchor verb conformance suite (VERB-REA-01, I-19).
//!
//! Cases:
//!
//!   - DrawerStore::reanchor_gated room move
//!   - DrawerStore::reanchor_gated lattice move
//!   - DrawerStore::reanchor_gated audit event appended
//!   - DrawerStore::reanchor_gated absent row → DrawerNotFound
//!   - Estate::reanchor_at empty args → InvalidContent
//!   - Estate::reanchor_at non-existent rowID → DrawerNotFound
//!   - Estate::reanchor_at to new room
//!   - Estate::reanchor_at to new lattice
//!   - Estate::reanchor_at bitmaps unchanged
//!   - Estate::reanchor_at audit entry written
//!   - Estate::reanchor_at both room and lattice simultaneously
//!   - reanchor on a Pending, Contested or Accepted drawer: the gate admits
//!     Mutate as a self-loop there, bitmaps unchanged, one `mutate` audit row
//!   - reanchor on a Withdrawn drawer: the gate refuses Mutate, the refusal is
//!     `InvalidContent("reanchor rejected by gate: ...")`, nothing is written

#[cfg(test)]
mod tests;
