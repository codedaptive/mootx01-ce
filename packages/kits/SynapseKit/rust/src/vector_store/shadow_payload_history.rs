//! The per-model record of routed shadow payload writes that `HotState`
//! keeps between a shadow build's staging and its commit.

use uuid::Uuid;

/// Routed shadow writes awaiting their commit, for the current or most recent build.
/// Every API write supplies a fresh row UUID, including replacements. Consuming
/// that UUID once reconciles the ordinary completion and notification paths;
/// rollback leaves its bytes uncounted, and replay has no pending UUID to consume.
pub(super) struct ShadowPayloadHistory {
    pub(super) epoch: u64,
    pub(super) generation: i64,
    pub(super) pending: std::collections::HashMap<Uuid, i64>,
}
