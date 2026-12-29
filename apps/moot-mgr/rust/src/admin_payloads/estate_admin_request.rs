// `EstateAdminRequest`: the provision request body.

use serde::{Deserialize, Serialize};

/// The provisioning request an admin client sends to create a new estate.
/// Validated by the engine before any storage is touched (MOOT_MGR_SPEC §16, Provision).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstateAdminRequest {
    /// Human-readable estate name (non-empty). Written to the manifest.
    #[serde(rename = "estateName")]
    pub estate_name: String,
    /// Composition kind: "GLK" | "CorpusOnly" | "LocusOnly" (EstateKind raw value).
    pub kind: String,
    /// Storage backend: "InMemory" | "SQLite" (EstateBackendKind raw value).
    pub backend: String,
    /// Zoom-window lower bound (UDC lattice). Must be <= zoom_window_high.
    #[serde(rename = "zoomWindowLow")]
    pub zoom_window_low: i64,
    /// Zoom-window upper bound.
    #[serde(rename = "zoomWindowHigh")]
    pub zoom_window_high: i64,
    /// Framework profile name (unqualified; GLK adds the kind prefix on write).
    #[serde(rename = "frameworkProfile")]
    pub framework_profile: String,
    /// Sync mode: "None" | "CloudKit" | "Federation" (SyncMode raw value).
    #[serde(rename = "syncMode")]
    pub sync_mode: String,
    /// Owner identifier stamped on the new estate's manifest (non-empty).
    pub owner: String,
}
