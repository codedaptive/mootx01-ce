// codechi:test rit
//! The offline chain from a V1_4 estate ends at CURRENT.

use genius_locus_kit::estate_format::EstateFormatVersion;

use super::support::{assert_row_intact_without_column, checkpoint_row, make_estate, read_stamp, NOW};

// ---------------------------------------------------------------------------
// §6 Chain from V1_4 ends at CURRENT (only when the 1.4→1.5 capsule is compiled)
// ---------------------------------------------------------------------------

#[cfg(feature = "migration-v1-4-to-v1-5")]
#[test]
fn v1_4_estate_runs_both_capsules_to_current() {
    use corpus_kit_providers::default_ensemble;
    use genius_locus_kit_migrations::MigrationChainExt;

    let (mut coord, handle, storage) = make_estate(EstateFormatVersion::V1_4, true);
    coord
        .upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble())
        .expect("chain from V1_4");
    assert_eq!(read_stamp(&storage), EstateFormatVersion::CURRENT);
    assert_row_intact_without_column(&checkpoint_row(&storage));
}
