// codechi:test rit
//! The offline migration chain carries the hop's unreadable grant ids out in its report.
use std::sync::Arc;
use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    GrantLifetime, GrantScope, GrantStore,
};
use genius_locus_kit_migrations::{MigrationChainExt, MigrationChainReport};
use persistence_kit::Storage;
use uuid::Uuid;

use super::support::{grant, set_columns, NOW};

/// A format-1.16 in-memory estate opened through a coordinator, holding one
/// grant row in neither wire form when `unreadable` is set, and none
/// otherwise. Returns the coordinator, the handle, and that row's id (`None`
/// when `unreadable` is false).
fn chain_estate(unreadable: bool) -> (genius_locus_kit::EstateCoordinator, genius_locus_kit::handle::EstateHandle, Option<Uuid>) {
    use locus_kit::drawer_store::DrawerStore;
    let store = Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(NOW, None).unwrap());
    let storage: Arc<dyn Storage> = store.storage().expect("InMemoryDrawerStore exposes storage");
    let grants = GrantStore::new(Arc::clone(&storage)).unwrap();
    let id = unreadable.then(|| {
        let g = grant(GrantScope::WholeEstate, GrantLifetime::Permanent, 1_780_272_000.0);
        grants.insert(&g).unwrap();
        set_columns(storage.as_ref(), g.id, "not json", r#"{"until":{"_0":1}}"#);
        g.id
    });
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_16, NOW).unwrap();
    let mut coord = genius_locus_kit::EstateCoordinator::new();
    let handle = coord.open(store as Arc<dyn DrawerStore>,
        locus_kit::estate_types::OwnerCredentials::new("grant-wire-form-chain"), 0, 100).unwrap();
    (coord, handle, id)
}

#[test]
fn the_migration_chain_carries_the_hops_unreadable_grant_ids_out_in_its_report() {
    let (mut coord, handle, id) = chain_estate(true);
    let report = coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(report.grant_unreadable_ids, vec![id.unwrap().to_string()],
        "the chain names the grant the owner must re-issue");
    // A second run finds the estate current; the hop does not run again.
    assert_eq!(coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW + 1, vec![corpus_kit::EmbeddingModelConfig::Deterministic]),
        Ok(MigrationChainReport::default()));
}

#[test]
fn a_clean_1_16_estate_runs_the_chain_with_no_unreadable_grant_ids() {
    let (mut coord, handle, _) = chain_estate(false);
    let report = coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert!(report.grant_unreadable_ids.is_empty());
}
