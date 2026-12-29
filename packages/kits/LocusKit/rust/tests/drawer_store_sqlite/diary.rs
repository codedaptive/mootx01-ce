// codechi:test zit
//! Diary round trip and last-N ordering on `SqliteDrawerStore`.

use locus_kit::diary_entry::DiaryEntry;
use locus_kit::drawer_store::DrawerStore;

use super::support::{NOW, TempDb, open_sqlite};

#[test]
fn diary_round_trip_and_lastn_ordering() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let e1 = DiaryEntry {
        id: "e1".to_string(),
        agent_name: "skippy".to_string(),
        entry: "first".to_string(),
        topic: "log".to_string(),
        wing: "wing_skippy".to_string(),
        room: "diary".to_string(),
        filed_at: NOW + 1,
        embedding_model_id: "test-v1".to_string(),
        tombstoned_at: None,
        removed_by_batch: None,
        operational_bitmap: 0,
        reward: None,
        reward_provenance: None,
    };
    let mut e2 = e1.clone();
    e2.id = "e2".to_string();
    e2.entry = "second".to_string();
    e2.filed_at = NOW + 2;
    store.add_diary_entry(&e1).unwrap();
    store.add_diary_entry(&e2).unwrap();
    // read_diary orders newest first.
    let last = store.read_diary("skippy", 1).unwrap();
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].id, "e2");
    let in_wing = store
        .read_diary_in_wing("skippy", "wing_skippy", 5)
        .unwrap();
    assert_eq!(in_wing.len(), 2);
}
