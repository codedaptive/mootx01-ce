use serde::Serialize;

use super::{EstateDrain, EstateEncoder, EstateFactModel, SharedContentMigration};

// `PartialEq` without `Eq`: the fact confidence floor is `f64`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EstateStatusData {
    pub estate_id: String,
    pub estate_name: String,
    pub memory_count: u64,
    pub fact_count: u64,
    pub fact_confidence_floor: f64,
    /// Published stored lanes, injected by the selected product host without inference.
    pub signals: Vec<genius_locus_kit::signal_read::SignalCapability>,
    /// One of `"current"`, `"missing"`, or `"stale"`. Computed from the
    /// stored `aria.fdc.recalced_data_version` meta key versus the pinned
    /// FDC recalculation version. Per data contract §5.
    pub fdc_recalculation: String,
    pub drains: Vec<EstateDrain>,
    /// Omitted rather than zeroed when unreadable; see the snapshot field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recall_trace_count: Option<u64>,
    pub sync_state: String,
    pub subjects_bearing: u64,
    pub subjects_eligible: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_content_migration: Option<SharedContentMigration>,
    /// Plugin/binary version-skew advisory. Omitted from the serialized
    /// object when no advisory was injected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_skew: Option<String>,
    /// Upstream-release advisory. Omitted when no provider is wired or the
    /// provider returned `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_available: Option<String>,
    /// Where each encoder runs; always present, empty when no encoder is
    /// activated.
    pub encoders: Vec<EstateEncoder>,
    /// Where each loaded fact-chain model runs on the compute ladder; always
    /// present, empty before any has loaded.
    pub fact_models: Vec<EstateFactModel>,
}
