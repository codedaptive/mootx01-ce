// maintenance_decision/drift_row.rs
//
// The `DriftRow` struct.

/// A scope/reference key paired with a drift fraction in `[0, 1]`, input to
/// the byReference-validity scan.
#[derive(Clone, Debug, PartialEq)]
pub struct DriftRow {
    pub key: String,
    pub drift_fraction: f32,
}
