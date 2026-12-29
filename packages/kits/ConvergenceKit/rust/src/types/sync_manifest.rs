use serde::{Deserialize, Serialize};
use std::sync::Arc;
use super::integrity_hook_fn::IntegrityHookFn;
use super::synced_table::SyncedTable;

/// Declarative configuration for a sync session.
/// JSON contract: camelCase field names.
///
/// ## Not fully Debug-derived
///
/// `SyncManifest` does not derive `Debug` because `Arc<dyn Fn(...)>` does not
/// implement `Debug`. A manual `Debug` impl (`sync_manifest_debug.rs`) prints
/// the hook presence without the closure body.
///
/// ## post_apply_integrity_hook — not serialised
///
/// The hook field uses `#[serde(skip)]` so it is omitted from JSON output
/// and defaults to `None` on deserialization. The JSON shape is kitID,
/// schemaVersion, zoneIdentifier, tables. The hook is a local runtime callback only.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncManifest {
    /// Serializes as "kitID" (the wire key), not "kitId".
    #[serde(rename = "kitID")]
    pub kit_id: String,
    pub schema_version: i32,
    pub zone_identifier: String,
    pub tables: Vec<SyncedTable>,
    /// Optional callback invoked once per pull batch AFTER all
    /// inbound records have been applied. See `AppliedBatch` for the contract.
    /// Not serialised — closures cannot be transmitted over the wire.
    #[serde(skip)]
    pub post_apply_integrity_hook: Option<IntegrityHookFn>,
    /// Local export policy; never transmitted to peers.
    #[serde(skip)]
    pub outbound_authorizer: Option<Arc<dyn crate::outbound_authorization::OutboundSyncAuthorizing>>,
}

impl SyncManifest {
    pub fn new(
        kit_id: impl Into<String>,
        schema_version: i32,
        zone_identifier: impl Into<String>,
        tables: Vec<SyncedTable>,
    ) -> Self {
        SyncManifest {
            kit_id: kit_id.into(),
            schema_version,
            zone_identifier: zone_identifier.into(),
            tables,
            post_apply_integrity_hook: None,
            outbound_authorizer: None,
        }
    }

    pub fn with_integrity_hook(mut self, hook: IntegrityHookFn) -> Self {
        self.post_apply_integrity_hook = Some(hook);
        self
    }

    pub fn table_named(&self, name: &str) -> Option<&SyncedTable> {
        self.tables.iter().find(|t| t.name == name)
    }
}
