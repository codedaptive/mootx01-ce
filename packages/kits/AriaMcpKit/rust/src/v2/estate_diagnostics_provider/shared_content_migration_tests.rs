// codechi:test rit
use genius_locus_kit_migrations::{SharedContentMigrationState, SharedContentReclaimStatus};

use super::SelectedEstateDiagnosticsAuthority;

#[test]
fn reclaim_status_maps_to_public_diagnostics_shape() {
    let mapped = SelectedEstateDiagnosticsAuthority::shared_content_migration(
        SharedContentReclaimStatus {
            state: Some(SharedContentMigrationState::ReclaimPending),
            estimated_reclaimable_bytes: Some(4096),
            reclaimed_bytes: None,
            live_reclaimable_bytes: Some(2048),
        },
    )
    .expect("persisted migration state must be reported");
    assert_eq!(mapped.state, "reclaimPending");
    assert_eq!(mapped.estimated_reclaimable_bytes, Some(4096));
    assert_eq!(mapped.reclaimed_bytes, None);
}

#[test]
fn absent_migration_record_stays_omitted() {
    assert_eq!(
        SelectedEstateDiagnosticsAuthority::shared_content_migration(
            SharedContentReclaimStatus {
                state: None,
                estimated_reclaimable_bytes: None,
                reclaimed_bytes: None,
                live_reclaimable_bytes: Some(2048),
            },
        ),
        None
    );
}
