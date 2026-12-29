use super::{JsonSeedFact, JsonSeedRecord, JsonSeedTunnel};

/// A fully validated seed file. Constructing one via `parse` IS phases 1–2
/// of the import: after it returns, every schema rule holds and the import
/// may proceed to estate work knowing the file cannot fail validation
/// mid-write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonSeedFile {
    pub format_version: i64,
    /// Non-empty seed name (carried into the receipt for traceability).
    pub name: String,
    /// Records in FILE ORDER — the validator never reorders them.
    pub records: Vec<JsonSeedRecord>,
    pub facts: Vec<JsonSeedFact>,
    pub tunnels: Vec<JsonSeedTunnel>,
}
