// codechi:test zit
//! KG facts filed for a drawer, and diary entries.
use super::*;

#[test]
fn add_kg_fact_and_kg_facts_for_drawer() {
    let store = open_store();
    let f = KGFact::new(
        "f1".to_string(),
        "alice".to_string(),
        "livesIn".to_string(),
        "berlin".to_string(),
        tid("d1"),
        NOW,
    );
    store.add_kg_fact(&f).unwrap();
    let rows = store.kg_facts_for_drawer(&tid("d1")).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].subject, "alice");
}

#[test]
fn diary_round_trip_and_lastn_ordering() {
    let store = open_store();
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
    let last = store.read_diary("skippy", 1).unwrap();
    // Newest first.
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].id, "e2");
    let in_wing = store
        .read_diary_in_wing("skippy", "wing_skippy", 5)
        .unwrap();
    assert_eq!(in_wing.len(), 2);
}
