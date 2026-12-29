// codechi:test zit
use super::super::*;
use super::support::*;

#[test]
fn uuid_typed_rows_classify_and_update_by_uppercase_identity() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    let rows = storage.row_store();
    let host_id = Uuid::parse_str("0F8E2A44-1111-4222-8333-444444444444").unwrap();
    let temporal_id = Uuid::parse_str("1F8E2A44-1111-4222-8333-444444444444").unwrap();
    let triple_id = Uuid::parse_str("2F8E2A44-1111-4222-8333-444444444444").unwrap();
    let subject = Uuid::parse_str("3F8E2A44-1111-4222-8333-444444444444").unwrap();
    for (id, subject_value, predicate, source) in [
        (host_id, TypedValue::Text("s".into()), "p", "mootx01"),
        (temporal_id, TypedValue::Uuid(subject), "temporal:valid_from", ""),
        (triple_id, TypedValue::Text("s".into()), "p", "3F8E2A44-1111-4222-8333-444444444444"),
    ] {
        rows.insert("kg_facts", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(id)),
            ("subject".into(), subject_value),
            ("predicate".into(), TypedValue::Text(predicate.into())),
            ("object".into(), TypedValue::Text("o".into())),
            ("sourceDrawerID".into(), TypedValue::Text(source.into())),
            ("adjectiveBitmap".into(), TypedValue::Bitmap(0)),
            ("provenanceBitmap".into(), TypedValue::Bitmap(0)),
            ("operationalBitmap".into(), TypedValue::Bitmap(0)),
        ])).unwrap();
    }
    let report = run(rows.as_ref(), &null_resolver).unwrap();
    assert_eq!(report.host_identities, 1);
    assert_eq!(report.triple_ids, 1);
    let facts = rows.query("kg_facts", None, &[], None, None).unwrap();
    let host = facts.iter().find(|row| row.get("id") == Some(&TypedValue::Uuid(host_id))).unwrap();
    assert_eq!(host.get("addedBy"), Some(&TypedValue::Text("mootx01".into())));
    assert_eq!(host.get("sourceDrawerID"), Some(&TypedValue::Text("".into())));
    let triple = facts.iter().find(|row| row.get("id") == Some(&TypedValue::Uuid(triple_id))).unwrap();
    assert_eq!(triple.get("foreignRecordID"), Some(&TypedValue::Text("3F8E2A44-1111-4222-8333-444444444444".into())));
    assert_eq!(triple.get("sourceDrawerID"), Some(&TypedValue::Text("".into())));
}

#[test]
fn every_class_lands_in_its_own_column_and_second_run_is_idempotent() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();

    let mut anchor = drawer("anchor-drawer");
    anchor.adjective_bitmap = ELEVATED_ADJECTIVE;
    anchor.provenance = 5;
    let anchor_id = anchor.id.clone();
    store.add_drawer(&anchor, NOW).unwrap();
    let mut imported = drawer("imported-drawer");
    imported.lineage_id = palace_lineage();
    store.add_drawer(&imported, NOW).unwrap();

    store.add_kg_fact(&fact("f-moot", "mootx01")).unwrap();
    store.add_kg_fact(&fact("f-aria", "aria-mcp-server")).unwrap();
    store.add_kg_fact(&fact("f-aria-old", "aria-mcp")).unwrap();
    store.add_kg_fact(&fact("f-gw", "Gateway")).unwrap();
    store.add_kg_fact(&fact("f-palace", "drawer_alpha_0001")).unwrap();
    store.add_kg_fact(&fact("f-triple", "t_fleet_0001")).unwrap();
    let mut temporal = fact("f-triple-temporal", "t_fleet_0001");
    temporal.subject = "t_fleet_0001".to_string();
    temporal.predicate = "temporal:valid_from".to_string();
    temporal.object = "2020-01-01".to_string();
    store.add_kg_fact(&temporal).unwrap();
    store.add_kg_fact(&fact("f-local", &anchor_id)).unwrap();
    store.add_kg_fact(&fact("f-mystery", "mystery-999")).unwrap();

    let storage = store.storage().unwrap();
    let report = run(storage.row_store().as_ref(), &palace_resolver).unwrap();

    assert_eq!(report.scanned, 9);
    assert_eq!(report.host_identities, 4);
    assert_eq!(report.foreign_palace_keys, 1);
    assert_eq!(report.triple_ids, 2);
    assert_eq!(report.local_drawer_ids, 1);
    assert_eq!(report.inheritance_applied, 1);
    assert_eq!(report.unclassified, 1);

    let get = |id: &str| store.get_kg_fact(id).unwrap().unwrap();
    for id in ["f-moot", "f-aria", "f-aria-old", "f-gw"] {
        let f = get(id);
        assert!(!f.added_by.is_empty() && f.source_drawer_id.is_empty());
    }
    let palace = get("f-palace");
    assert_eq!(palace.foreign_source_key, "drawer_alpha_0001");
    assert!(palace.source_drawer_id.is_empty());
    let triple = get("f-triple");
    assert_eq!(triple.foreign_record_id, "t_fleet_0001");
    assert!(triple.source_drawer_id.is_empty());
    let local = get("f-local");
    assert_eq!(local.source_drawer_id, anchor_id);
    assert_eq!(local.adjective_bitmap, ELEVATED_ADJECTIVE);
    assert_eq!(local.provenance_bitmap, 5);
    let mystery = get("f-mystery");
    assert_eq!(mystery.source_drawer_id, "mystery-999");
    assert!(mystery.added_by.is_empty());

    let before = store.all_kg_facts_including_retired().unwrap();
    let second = run(storage.row_store().as_ref(), &palace_resolver).unwrap();
    assert_eq!(second.scanned, 2);
    assert_eq!(second.local_drawer_ids, 1);
    assert_eq!(second.unclassified, 1);
    assert_eq!(second.host_identities, 0);
    assert_eq!(second.inheritance_applied, 0);
    let after = store.all_kg_facts_including_retired().unwrap();
    assert_eq!(after, before, "a second run must change nothing");
}

#[test]
fn multi_match_stays_put() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let mut imported = drawer("imported-drawer");
    imported.lineage_id = palace_lineage();
    store.add_drawer(&imported, NOW).unwrap();

    store.add_kg_fact(&fact("f-ambiguous", "t_ambiguous_0001")).unwrap();
    let mut temporal = fact("f-ambiguous-temporal", "");
    temporal.subject = "t_ambiguous_0001".to_string();
    temporal.predicate = "temporal:valid_to".to_string();
    store.add_kg_fact(&temporal).unwrap();

    let ambiguous_resolver = |key: &str| -> Uuid {
        if key == "t_ambiguous_0001" {
            palace_lineage()
        } else {
            Uuid::nil()
        }
    };
    let storage = store.storage().unwrap();
    let report = run(storage.row_store().as_ref(), &ambiguous_resolver).unwrap();

    assert_eq!(report.scanned, 1);
    assert_eq!(report.unclassified, 1);
    let f = store.get_kg_fact("f-ambiguous").unwrap().unwrap();
    assert_eq!(
        f.source_drawer_id, "t_ambiguous_0001",
        "a multi-match value must never be moved on a guess"
    );
}

#[test]
fn nonzero_bitmaps_are_never_clobbered() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let mut anchor = drawer("anchor-drawer");
    anchor.adjective_bitmap = 32 << 6;
    anchor.provenance = 7;
    let anchor_id = anchor.id.clone();
    store.add_drawer(&anchor, NOW).unwrap();

    let mut retired = fact("f-retired", &anchor_id);
    retired.adjective_bitmap = 18;
    store.add_kg_fact(&retired).unwrap();

    let storage = store.storage().unwrap();
    let report = run(storage.row_store().as_ref(), &null_resolver).unwrap();

    assert_eq!(report.local_drawer_ids, 1);
    assert_eq!(report.inheritance_applied, 0);
    let f = store.get_kg_fact("f-retired").unwrap().unwrap();
    assert_eq!(f.adjective_bitmap, 18);
    assert_eq!(f.provenance_bitmap, 0);
}

#[test]
fn retired_facts_are_still_migrated() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    store.add_kg_fact(&fact("f-retired-host", "mootx01")).unwrap();
    store.withdraw_kg_fact("f-retired-host", "test-actor", None, NOW).unwrap();

    let storage = store.storage().unwrap();
    let report = run(storage.row_store().as_ref(), &null_resolver).unwrap();

    assert_eq!(report.host_identities, 1);
    let f = store.get_kg_fact("f-retired-host").unwrap().unwrap();
    assert_eq!(f.added_by, "mootx01");
    assert!(f.source_drawer_id.is_empty());
    assert_eq!(f.adjective_bitmap & 0x3F, 18);
}
