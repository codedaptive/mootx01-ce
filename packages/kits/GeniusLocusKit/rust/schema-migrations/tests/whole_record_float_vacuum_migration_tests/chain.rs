// codechi:test rit
//! The offline chain: from V1_5 it runs this capsule; from V1_7 it skips it and the rows survive.

use genius_locus_kit::estate_format::EstateFormatVersion;

use super::support::{claim_lanes, graph_count, kind_count, make_estate, ordered_ids, read_stamp, NOW};

// ---------------------------------------------------------------------------
// §5 Chain from V1_5 ends at CURRENT
// ---------------------------------------------------------------------------

#[cfg(feature = "migration-v1-5-to-v1-6")]
#[test]
fn v1_5_estate_runs_both_capsules_to_current() {
    use genius_locus_kit_migrations::MigrationChainExt;
    let (mut coord, handle, storage) = make_estate(EstateFormatVersion::V1_5);
    coord
        .upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic])
        .expect("chain from v1_5");
    assert_eq!(read_stamp(&storage), EstateFormatVersion::CURRENT);
    assert_eq!(kind_count(&storage, 1), 0);
    assert_eq!(graph_count(&storage), 0);
    assert_eq!(kind_count(&storage, 0), 2);
    assert_eq!(kind_count(&storage, 2), 2);
}

// ---------------------------------------------------------------------------
// §8 Chain from V1_7 skips this capsule: the rows survive
// ---------------------------------------------------------------------------

/// The chain runs this capsule only when `found < V1_7`. An estate stamped
/// exactly V1_7 carries the rows the capsule would delete, so their survival
/// is what shows the guard skipped it: without the guard the kind 1 count
/// drops to 0, the graph row goes and the lane-1 claim is released, and each
/// of those assertions goes red.
#[cfg(feature = "migration-v1-7-to-v1-8")]
#[test]
fn v1_7_estate_keeps_the_rows_because_the_chain_skips_the_capsule() {
    use genius_locus_kit_migrations::MigrationChainExt;
    let (mut coord, handle, storage) = make_estate(EstateFormatVersion::V1_7);
    let before = ordered_ids(&storage);
    coord
        .upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic])
        .expect("chain from V1_7");
    assert_eq!(read_stamp(&storage), EstateFormatVersion::CURRENT);
    assert_eq!(kind_count(&storage, 1), 2, "the guard kept the float rows");
    assert_eq!(graph_count(&storage), 1, "the guard kept the graph row");
    assert_eq!(claim_lanes(&storage), vec![0, 1], "the guard kept the lane-1 claim");
    assert_eq!(kind_count(&storage, 0), 2);
    assert_eq!(kind_count(&storage, 2), 2);
    assert_eq!(ordered_ids(&storage), before);
}
