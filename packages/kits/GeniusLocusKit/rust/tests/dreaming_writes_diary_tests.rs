// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, VerbDispatchError};
use locus_kit::{diary_entry::DiaryEntry, drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials};

#[test]
fn add_diary_entry_preserves_fields_and_lifecycle() {
    for (quiesced, model, expected_model) in [(false, "model-v1", "model-v1"), (true, "", "no-embedding")] {
        let mut kit = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_800_000_000_000, None).unwrap());
        let handle = kit.open(store, OwnerCredentials::new("diary"), 0, 100).unwrap();
        let entry = DiaryEntry {
            id: "maintenance-1773500966535-0".into(), agent_name: "maintenance-daemon".into(),
            entry: "cycle complete".into(), topic: "maintenance".into(), wing: "custom-wing".into(),
            room: "custom-room".into(), filed_at: 1_773_500_966, embedding_model_id: model.into(),
            tombstoned_at: None, removed_by_batch: Some("batch-1".into()), operational_bitmap: 16,
            reward: Some(0.75), reward_provenance: Some("user-rating".into()),
        };
        if quiesced { kit.quiesce(&handle).unwrap(); }
        kit.add_whole_diary_entry(&handle, &entry).unwrap();
        let mut expected = entry.clone();
        expected.embedding_model_id = expected_model.into();
        assert_eq!(kit.estate_for(&handle).unwrap().read_diary("maintenance-daemon", 10).unwrap(), vec![expected]);
        assert!(matches!(kit.add_whole_diary_entry(&handle, &entry), Err(VerbDispatchError::Verb(_))));
        kit.close(&handle).unwrap();
        assert!(matches!(kit.add_whole_diary_entry(&handle, &entry), Err(VerbDispatchError::EstateNotOpen { .. })));
    }
}
