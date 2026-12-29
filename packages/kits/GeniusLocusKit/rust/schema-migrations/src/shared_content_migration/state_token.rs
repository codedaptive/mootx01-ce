// The camelCase token the record serializes for each migration state.

use super::SharedContentMigrationState;

pub(super) fn state_token(state: SharedContentMigrationState) -> &'static str {
    match state {
        SharedContentMigrationState::Discovered => "discovered",
        SharedContentMigrationState::CanonicalValidated => "canonicalValidated",
        SharedContentMigrationState::LegacyInventoryCaptured => "legacyInventoryCaptured",
        SharedContentMigrationState::LegacyDerivedCleared => "legacyDerivedCleared",
        SharedContentMigrationState::LegacySchemaRetired => "legacySchemaRetired",
        SharedContentMigrationState::DrawerIndexRebuilt => "drawerIndexRebuilt",
        SharedContentMigrationState::BasesTrained => "basesTrained",
        SharedContentMigrationState::ProvidersCovered => "providersCovered",
        SharedContentMigrationState::Verified => "verified",
        SharedContentMigrationState::ReclaimPending => "reclaimPending",
        SharedContentMigrationState::Complete => "complete",
    }
}
