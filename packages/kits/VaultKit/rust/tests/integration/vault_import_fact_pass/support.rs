//! The estate, vault, import and drain-status helpers the fact-pass tests share.

use std::{path::Path, sync::{Arc, Mutex}};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    coordinator::DrainStatus,
    estate_database_classifier::{classify, EstateDatabaseState},
    handle::EstateHandle, EstateCoordinator, EstateKind, EstateLifetime,
    EstateProvisionParams,
    SyncMode,
};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials, kg_fact::KGFactOrigin,
};
use persistence_kit::Storage;
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge};

use super::fakes::StubEncoder;
use crate::common;
use common::TempPath;

pub(crate) const NOW: i64 = 1_790_000_000_000;

pub(crate) fn estate_with_an_owed_fact(storage: Arc<dyn Storage>) -> (EstateCoordinator, EstateHandle) {
    let new_database = match classify(storage.as_ref()) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).expect("store"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("vault-import-fact-pass"),
            EstateProvisionParams {
                estate_name: "Vault Import Fact Pass".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Ephemeral,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    coord
        .add_kg_fact_with_id_and_origin(
            &handle, "fact-owed", "alpha project", "is owned by", "the beta team", "",
            &KGFactOrigin::default(), NOW,
        )
        .expect("file fact");
    assert_eq!(coord.estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 1);
    coord.register_span_encoder(&handle, Arc::new(StubEncoder::new()));
    (coord, handle)
}

pub(crate) fn one_note_vault(tag: &str) -> TempPath {
    let vault = TempPath::dir(&format!("vaultkit-fact-pass-{tag}"));
    let note = vault.path().join("Notes/Alpha.md");
    std::fs::create_dir_all(note.parent().unwrap()).expect("mkdir");
    std::fs::write(&note, "---\nroom: research\n---\nThe alpha project notes.\n").expect("write note");
    vault
}

pub(crate) fn import(coord: &Arc<Mutex<EstateCoordinator>>, handle: &EstateHandle, vault: &Path) {
    VaultBridge::new(Arc::clone(coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default())
        .import_vault(vault, handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");
}

pub(super) fn fact_lane_pending(coord: &EstateCoordinator, handle: &EstateHandle) -> usize {
    coord
        .drain_statuses_at(handle, NOW)
        .expect("drain statuses")
        .into_iter()
        .find(|lane| lane.name == DrainStatus::FACT_VECTORS_NAME)
        .expect("fact-vector lane")
        .pending
}
