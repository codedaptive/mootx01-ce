// codechi:test rit
//! The orphan guard through PersistenceKit's public path.

use crate::common;
use common::ScratchDir;

use super::support::*;
use super::support_asserts::*;

/// The guard through this kit's public path (rulings R-34, R-26): an app calls
/// `persistence_kit::encryption::check_pre_encryption_orphan` and names the error
/// as `persistence_kit::estate_migration::MigrationError`, so it never reaches past
/// PersistenceKit into EstateEncryption. On an orphan the kit path refuses with
/// `PreEncryptionOrphan` whose `recovery` is the aside path, carries the published
/// guard's text unchanged, and creates nothing. With the aside removed it passes.
#[test]
fn kit_public_path_guard_refuses_orphan_and_passes_without_aside() {
    use persistence_kit::estate_migration::MigrationError;

    let scratch = ScratchDir::new("pk_orphan_kit_path");
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    let expected = guard_text(&estate);

    let err = match persistence_kit::encryption::check_pre_encryption_orphan(&estate) {
        Err(e @ MigrationError::PreEncryptionOrphan { .. }) => e,
        other => panic!("the kit path must refuse an orphan with PreEncryptionOrphan, got {other:?}"),
    };
    if let MigrationError::PreEncryptionOrphan { recovery } = &err {
        assert_eq!(recovery, &aside.display().to_string(), "the refusal's recovery is the aside path");
    }
    assert_eq!(err.to_string(), expected, "the kit path carries the published guard text unchanged");
    assert_absent(&estate);
    assert_listing(&dir, &[ESTATE_ASIDE_NAME]);

    std::fs::remove_file(&aside).expect("remove the aside");
    persistence_kit::encryption::check_pre_encryption_orphan(&estate)
        .expect("with no aside the estate is new, and the kit path passes");
}
