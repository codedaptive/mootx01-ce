//! `VectorStoreHNSWAdapter`: the production HNSW maintenance handle over a live `VectorStore`.

/// Production implementation of `HNSWGraphMaintenance` backed by a live
/// `VectorStore`. Injected into the resident `AutonomicGovernor` via
/// `set_hnsw_maintenance` so the REM-BETA duty path compacts HNSW tombstones
/// and reclaims superseded vector generations.
///
/// Implements the compaction and reclaim maintenance methods by delegating to
/// the VectorStore's public surface. Both methods are non-fatal on failure
/// (return `false`), so a single storage error does not abort the rest of the
/// BETA cycle.
///
/// Installed by `configure_hnsw_from_registry`, which `EstateHost::launch`
/// (`estate_host/estate_host_launch.rs`) calls after the governor is built,
/// using the estate's live `Arc<VectorStore>` from the coordinator. The same
/// adapter serves the one-shot dream path (BETA runs in
/// `run_beta_cycle_entry` through `run_rem_cycles`).
///
/// `pub` so integration tests in AriaMcpKit can verify the production wiring
/// sequence without internal access to the governor's private field.
pub struct VectorStoreHNSWAdapter(pub(super) std::sync::Arc<synapsekit::VectorStore>);

impl VectorStoreHNSWAdapter {
    /// Wrap a live `Arc<VectorStore>` into the HNSW maintenance adapter.
    pub fn new(vs: std::sync::Arc<synapsekit::VectorStore>) -> Self {
        Self(vs)
    }
}
