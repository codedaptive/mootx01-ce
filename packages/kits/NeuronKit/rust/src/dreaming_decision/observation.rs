// dreaming_decision/observation.rs
//
// The `Observation` struct.

/// A latent co-recall candidate built from drained dreaming-queue windows.
/// `endpoint_a` / `endpoint_b` are the two drawer IDs; `attempts` is the
/// cumulative co-recall count (from `DreamingDaemon.co_recall_counts`).
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    pub endpoint_a: String,
    pub endpoint_b: String,
    pub attempts: i64,
    pub evidence_targets: Vec<String>,
}
