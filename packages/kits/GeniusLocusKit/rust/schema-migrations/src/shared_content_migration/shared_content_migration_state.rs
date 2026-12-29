// The shared-content migration's persisted state machine.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SharedContentMigrationState {
    Discovered,
    CanonicalValidated,
    LegacyInventoryCaptured,
    LegacyDerivedCleared,
    LegacySchemaRetired,
    DrawerIndexRebuilt,
    BasesTrained,
    ProvidersCovered,
    Verified,
    ReclaimPending,
    Complete,
}
