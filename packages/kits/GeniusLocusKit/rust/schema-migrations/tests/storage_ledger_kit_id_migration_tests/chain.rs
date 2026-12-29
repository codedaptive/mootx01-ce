// codechi:test rit
//! The full offline chain from a V1_0 estate carrying the old rows ends at CURRENT.

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit_migrations::STORAGE_LEDGER_KIT_ID_RENAMES;

use super::support::{make_estate, read_stamp, version, NOW};

// ---------------------------------------------------------------------------
// §6 Full chain from V1_0 (only when migration-floor-1-0 is enabled)
// ---------------------------------------------------------------------------

#[cfg(feature = "migration-v1-0-to-v1-1")]
#[test]
fn v1_0_estate_with_old_rows_runs_full_chain_to_current() {
    use corpus_kit_providers::default_ensemble;
    use genius_locus_kit_migrations::{compiled_floor, MigrationChainExt};

    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    let (mut coord, handle, storage) = make_estate(EstateFormatVersion::V1_0, true);
    assert_eq!(compiled_floor(), Some(EstateFormatVersion::V1_0));
    coord
        .upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble())
        .expect("full chain must succeed on an empty v1_0 estate");
    assert_eq!(
        read_stamp(&storage),
        EstateFormatVersion::CURRENT,
        "full chain must end at the current format"
    );
    assert!(version(&storage, pairs.vector_store.to) >= 6);
    assert!(version(&storage, pairs.representation_claims.to) >= 1);
}
