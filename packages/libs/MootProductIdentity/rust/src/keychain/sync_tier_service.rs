// keychain/sync_tier_service.rs — the Keychain service for one sync tier.

use super::SYNC_TIER_SERVICE_PREFIX;

/// The service for one sync tier: the prefix plus the tier's raw value.
pub fn sync_tier_service(tier: &str) -> String {
    format!("{SYNC_TIER_SERVICE_PREFIX}{tier}")
}
