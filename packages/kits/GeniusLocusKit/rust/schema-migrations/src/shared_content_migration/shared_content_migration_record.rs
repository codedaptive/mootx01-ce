// The durable shared-content migration record.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::{CircuitBreakerState, SharedContentMigrationState};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedContentMigrationRecord {
    pub state: SharedContentMigrationState,
    #[serde(rename = "detectedLayout")]
    pub detected_layout: String,
    #[serde(rename = "legacyChunkIDs")]
    pub legacy_chunk_ids: Vec<String>,
    #[serde(rename = "legacyVectorKeys")]
    pub legacy_vector_keys: Vec<String>,
    #[serde(rename = "protectedBaseline")]
    pub protected_baseline: BTreeMap<String, String>,
    /// Rebuild resume cursor: the last id of the last committed batch of the
    /// `DrawerIndexRebuilt` walk, in the intake's training order
    /// (`active_content_ids`: filed_at, content bytes, id with ASCII case
    /// folded, then id bytes). A hint for where a resumed walk continues,
    /// never proof of coverage: a resumed run reconciles the ids before it.
    #[serde(rename = "rebuildCursor")]
    pub rebuild_cursor: Option<String>,
    /// Drawers the rebuild has covered: a running figure while the step
    /// walks, the active list's size once the step completes.
    #[serde(rename = "rebuiltContentCount")]
    pub rebuilt_content_count: usize,
    #[serde(rename = "estimatedReclaimableBytes")]
    pub estimated_reclaimable_bytes: Option<i64>,
    /// Filesystem bytes actually released by the maintenance pass at
    /// completion (None until `complete_shared_content_reclaim` runs).
    #[serde(rename = "reclaimedBytes", default)]
    pub reclaimed_bytes: Option<i64>,
    /// Inventory counts persisted at completion. The bulky ID lists are trimmed
    /// from the record: a 1.1M-key inventory held about 60 MB in the row. The
    /// evidence is consumed at verification.
    #[serde(rename = "legacyChunkCount", default)]
    pub legacy_chunk_count: Option<usize>,
    #[serde(rename = "legacyVectorKeyCount", default)]
    pub legacy_vector_key_count: Option<usize>,
    /// The ensemble/configuration fingerprint the migration completed under.
    /// Wiring a different configuration over a completed record is a follow-on
    /// upgrade, never trusted as complete.
    #[serde(rename = "ensembleFingerprint", default)]
    pub ensemble_fingerprint: Option<String>,
    /// Per-provider basis generations (model_id → basis digest) recorded
    /// at `basesTrained` and re-verified at `verified`.
    #[serde(rename = "providerGenerations", default)]
    pub provider_generations: Option<BTreeMap<String, String>>,
    /// Circuit-breaker failure tracking. None on old records (backward-compatible:
    /// serde `default` deserializes absent JSON keys as None).
    #[serde(rename = "circuitBreaker", default)]
    pub circuit_breaker: Option<CircuitBreakerState>,
}
