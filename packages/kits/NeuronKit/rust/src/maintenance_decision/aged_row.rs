// maintenance_decision/aged_row.rs
//
// The `AgedRow` struct.

/// An id paired with an age in seconds (the actor computes `now - filedAt`
/// / `now - tombstonedAt`), input to the decay and tombstone scans.
#[derive(Clone, Debug, PartialEq)]
pub struct AgedRow {
    pub id: String,
    pub age_seconds: f64,
}
