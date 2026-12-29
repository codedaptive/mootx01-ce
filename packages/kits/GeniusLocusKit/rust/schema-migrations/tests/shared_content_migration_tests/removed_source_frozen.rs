// codechi:test rit
//! The removed-source owner survives the offline chain, the frozen wire and a frozen reopen.

use std::sync::Arc;

use corpus_kit::removed_source_store::RemovedSourceStore;
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit_migrations::MigrationChainExt;

use super::legacy_estate::make_legacy_estate;
use super::support::{
    assert_removed_owner_retained, close_sqlite_estate, reopen_sqlite_estate, stamp_format, stored_format, NOW,
};

#[test]
// slow: a legacy SQLite estate runs the offline chain, frozen wiring and a fresh-instance frozen reopen while checking owner-table retention.
fn removed_source_retirement_frozen_same_storage_and_reopen() {
    let mut est = make_legacy_estate(&["Frozen removed-source drawer."], false, true);
    RemovedSourceStore::new(Arc::clone(&est.storage))
        .mark_removed(&est.drawer_ids[0], NOW)
        .expect("seed a removed source");
    stamp_format(&est.storage, EstateFormatVersion::V1_0);
    est.coord
        .upgrade_estate(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, default_ensemble())
        .expect("offline chain over the genuine legacy estate");
    assert_eq!(
        stored_format(&est.storage),
        Some(EstateFormatVersion::CURRENT)
    );
    assert_removed_owner_retained(&est.storage, "after the offline chain");

    let composite = genius_locus_kit::hydration::replication_schema();
    let composite_version = est
        .storage
        .current_schema_version_for(&composite.kit_id)
        .expect("composite version");
    assert_eq!(composite_version, composite.version);
    est.coord
        .wire_glk_substores_readonly(
            &est.handle,
            Arc::clone(&est.storage),
            default_ensemble(),
            NOW,
        )
        .expect("frozen wire on the migrated estate");
    assert_removed_owner_retained(&est.storage, "after the frozen wire");
    assert_eq!(
        est.storage
            .current_schema_version_for(&composite.kit_id)
            .expect("composite version after the wire"),
        composite_version
    );

    let path = est.path.clone();
    close_sqlite_estate(est.coord, &est.handle, est.storage);
    let (mut frozen, frozen_handle, frozen_storage) = reopen_sqlite_estate(&path);
    frozen
        .wire_glk_substores_readonly(
            &frozen_handle,
            Arc::clone(&frozen_storage),
            default_ensemble(),
            NOW,
        )
        .expect("frozen wire on the reopened estate");
    assert_removed_owner_retained(&frozen_storage, "after the reopen and frozen wire");
    assert_eq!(
        frozen_storage
            .current_schema_version_for(&composite.kit_id)
            .expect("composite version after the reopen"),
        composite_version,
        "the frozen reopen leaves the composite's version unchanged"
    );
    assert!(
        !composite
            .tables
            .iter()
            .any(|table| table.name == "removed_sources"),
        "the composite declaration excludes the owner table"
    );
    assert!(
        !corpus_kit::attached_component_declarations()
            .iter()
            .flat_map(|component| &component.tables)
            .any(|table| table.name == "removed_sources"),
        "the attached Corpus components exclude the owner table"
    );
    close_sqlite_estate(frozen, &frozen_handle, frozen_storage);
}
