//! `EstateProvisionParams`: Provisioning parameters for `EstateCoordinator::provision`.

use super::*;

/// Provisioning parameters for `EstateCoordinator::provision`.
#[derive(Debug, Clone)]
pub struct EstateProvisionParams {
    pub estate_name: String,
    pub kind: EstateKind,
    pub zoom_window_low: i64,
    pub zoom_window_high: i64,
    pub framework_profile: String,
    pub sync_mode: SyncMode,
    /// Key-material lifetime declaration. Defaults to `EstateLifetime::Durable`.
    /// Struct-literal construction must set this field; `..Default::default()`
    /// inherits Durable.
    pub lifetime: EstateLifetime,
}
