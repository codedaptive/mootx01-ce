// codechi:test rit
//! The estate manifest: a whole-record provider keeps the rows; the span encoder still vacuums.

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{WholeRecordFloatVacuumMigrationExt, WholeRecordFloatVacuumMigrationReport};

use super::support::{claim_lanes, graph_count, kind_count, make_estate, read_stamp, NOW};

// ---------------------------------------------------------------------------
// §7 The audition build keeps a whole-record provider's rows
// ---------------------------------------------------------------------------

#[test]
fn whole_record_provider_in_the_manifest_keeps_the_rows() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_6);
    coord.provision_embedding_provider(&handle, "apple-nl-v1").unwrap();
    let report = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!(
        report,
        WholeRecordFloatVacuumMigrationReport {
            float_rows: 0,
            graph_rows: 0,
            claims_released: 0,
            vacuumed: false,
            format: EstateFormatVersion::V1_7,
        }
    );
    assert_eq!(kind_count(&storage, 1), 2);
    assert_eq!(graph_count(&storage), 1);
    assert_eq!(claim_lanes(&storage), vec![0, 1]);
    // The 1.6→1.7 capsule stamps V1_7 (not the chain's CURRENT).
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_7);
}

#[test]
fn span_encoder_in_the_manifest_still_vacuums() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_6);
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .unwrap();
    let report = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert!(report.vacuumed);
    assert_eq!(kind_count(&storage, 1), 0);
    // The 1.6→1.7 capsule stamps V1_7 (not the chain's CURRENT).
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_7);
}
