// codechi:test rit
// Every moved preference reads and writes through the table, and a manifest
// row alone is not read.

use std::sync::Arc;

use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit::preferred_worker::FeaturePreference;
use genius_locus_kit::{coordinator::ModesManifest, EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{stamp, NOW};

// ---------------------------------------------------------------------------
// Every moved preference reads and writes through the table
// ---------------------------------------------------------------------------

fn open_estate() -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("settings"), 0, 100).unwrap();
    (coordinator, handle, store)
}

#[test]
fn the_writers_land_table_rows_the_manifest_holds_none_and_the_readers_read_them() {
    let (kit, handle, store) = open_estate();
    kit.provision_preference(&handle, EstatePreferenceKey::Consolidation, EstatePreferenceValue::Off, NOW).unwrap();
    kit.provision_preference(&handle, EstatePreferenceKey::ChestRecallDiversity, EstatePreferenceValue::On, NOW).unwrap();
    kit.provision_fact_confidence_floor(&handle, 0.25, NOW).unwrap();
    kit.provision_modes_config(&handle, &ModesManifest { sticky_enabled: false, coaching_calls: 7 }, NOW).unwrap();
    let mut feature = FeaturePreference::enabled("lattice-score");
    feature.enabled = false;
    kit.set_feature_preference(&handle, &feature, NOW).unwrap();
    let table = kit.preference_table(&handle).unwrap();
    assert_eq!(table.setting("consolidation").unwrap().as_deref(), Some("off"));
    assert_eq!(table.setting("chest_recall_diversity").unwrap().as_deref(), Some("on"));
    assert_eq!(table.setting("fact_confidence_floor").unwrap().as_deref(), Some("0.25"));
    assert!(table.setting("modes_config").unwrap().is_some());
    assert_eq!(
        table.settings("feature_preference.").unwrap().keys().cloned().collect::<Vec<_>>(),
        vec!["feature_preference.lattice-score".to_string()]
    );
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    assert_eq!(stamp(storage.as_ref(), "consolidation").as_deref(), Some("2026-09-21T14:13:20Z"));
    let estate = kit.estate_for(&handle).unwrap();
    for key in ["consolidation", "chest_recall_diversity", "fact_confidence_floor", "modes_config", "feature_preference.lattice-score"] {
        assert_eq!(estate.meta(key).unwrap(), None, "the manifest holds no {key}");
    }
    assert_eq!(kit.provisioned_preference(&handle, EstatePreferenceKey::Consolidation).unwrap(), EstatePreferenceValue::Off);
    assert_eq!(kit.provisioned_fact_confidence_floor(&handle).unwrap(), 0.25);
    assert_eq!(kit.provisioned_modes_config(&handle).unwrap(), ModesManifest { sticky_enabled: false, coaching_calls: 7 });
    assert!(!kit.feature_preference(&handle, "lattice-score").unwrap().enabled);
    assert!(kit.worker_preferences(&handle).unwrap()["feature_preference.lattice-score"].contains(r#""enabled":false"#));
}

#[test]
fn a_manifest_row_alone_is_not_read() {
    let (kit, handle, _store) = open_estate();
    let estate = kit.estate_for(&handle).unwrap();
    estate.set_meta("consolidation", "off").unwrap();
    estate.set_meta("cross_encoder_routing", "off").unwrap();
    estate.set_meta("fact_confidence_floor", "0.9").unwrap();
    estate.set_meta("modes_config", r#"{"coaching_calls":3,"sticky_enabled":false}"#).unwrap();
    estate.set_meta("feature_preference.lattice-score", r#"{"enabled":false,"task_id":"lattice-score"}"#).unwrap();
    assert_eq!(kit.provisioned_preference(&handle, EstatePreferenceKey::Consolidation).unwrap(), EstatePreferenceValue::On);
    assert!(kit.provisioned_recall_route_preferences(&handle)["cross_encoder_routing"]);
    assert_eq!(kit.stored_fact_confidence_floor(&handle).unwrap(), None);
    assert_eq!(kit.provisioned_modes_config(&handle).unwrap(), ModesManifest::default());
    assert!(kit.feature_preference(&handle, "lattice-score").unwrap().enabled);
    assert_eq!(kit.worker_preference_json(&handle, "feature_preference.lattice-score").unwrap(), None);
}
