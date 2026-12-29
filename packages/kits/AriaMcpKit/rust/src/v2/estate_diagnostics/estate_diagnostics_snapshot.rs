use uuid::Uuid;

use super::{
    DiagnosticsMemory, EstateDrain, EstateEncoder, EstateFactModel, EstateRebuildState, EstateTiming,
    SharedContentMigration,
};

/// A current read of the selected estate. For the map the provider retains
/// the fixed sensitivity ceiling information for every memory and this
/// service applies it before deriving any structural name or room count. The
/// status counts arrive already counted under the same ceiling by the store
/// (LocusKit `count_status_drawers` / `count_status_kg_facts`), so a status
/// read loads no drawer row.
// `PartialEq` without `Eq`: the fact confidence floor is `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct EstateDiagnosticsSnapshot {
    pub estate_id: Uuid,
    pub estate_name: String,
    pub mounted: bool,
    /// Read by `Map` only; empty for every other operation.
    pub memories: Vec<DiagnosticsMemory>,
    /// Untombstoned, bulk-exportable drawers in Cluster A; read by `Status`.
    pub memory_count: u64,
    /// Every active kg-fact that passes derivation acceptance, provisional or
    /// accepted; read by `Status`.
    pub fact_count: u64,
    pub drains: Vec<EstateDrain>,
    pub rebuild: EstateRebuildState,
    pub matrix: Option<serde_json::Value>,
    pub last_maintenance: Option<serde_json::Value>,
    /// The running basis retrain's latest report (`data.progress`): phase,
    /// model_id, done, total. `None` when no rebuild is running.
    pub rebuild_progress: Option<serde_json::Value>,
    pub timing: EstateTiming,
    /// Stored value of `aria.fdc.recalced_data_version` from the estate meta
    /// table. `None` means the key has never been written (no floor set yet).
    /// Read by `Status`; left `None` by `Ping`, `Map`, and other operations.
    pub fdc_floor: Option<String>,
    /// Recall-trace depth, or `None` when the count could not be read.
    ///
    /// `None` is NOT zero, and the distinction is the point: a fabricated
    /// zero is indistinguishable from a genuinely empty trace table and would
    /// lie about how deep the reward pipeline is.
    pub recall_trace_count: Option<u64>,
    /// Sync backend state, or `local-only` when no engine is wired.
    pub sync_state: String,
    /// Every drawer row in the estate, read by `Ping` for the LSA backstop
    /// declaration; `None` when the count could not be read.
    pub drawer_rows: Option<u64>,
    /// Subject debt, counted over the sensitivity-visible, non-empty set.
    pub subjects_bearing: u64,
    pub subjects_eligible: u64,
    /// Present only once a migration record exists.
    pub shared_content_migration: Option<SharedContentMigration>,
    /// The estate-wide fact confidence floor (contract 2.0.0 C17), read by
    /// `Status`; 0 for the other operations and for an estate that set none.
    pub fact_confidence_floor: f64,
    /// Where each encoder runs (GeniusLocusKit `encoder_placements`); read by
    /// `Status`, left empty by every other operation.
    pub encoders: Vec<EstateEncoder>,
    /// Where each fact-chain model this process loaded runs (ModelRuntimeKit
    /// `ModelPlacements`); read by `Status`, left empty by every other operation.
    pub fact_models: Vec<EstateFactModel>,
}
