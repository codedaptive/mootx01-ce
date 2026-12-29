// codechi:test rit
//! Expunge lineage siblings filed or raced as the expunge opens, and the orphan seal.
use super::*;

/// LOCUSKIT_SPEC § 5 B-8b: a sibling joins the target's lineage as the expunge
/// opens its transaction. The expunge reads the chain inside that
/// transaction, so it walks the sibling and scrubs it, and lists it in
/// `scrubbed_ids`; a chain read before the transaction would miss it.
#[test]
fn a_sibling_filed_as_the_expunge_opens_is_walked_and_scrubbed() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let racing = Arc::new(RacingStorage { inner: inner.clone(), race: Mutex::new(None) });
    let store = InMemoryDrawerStore::with_dyn_storage(racing.clone(), NOW, None).unwrap();
    let (target, sibling) = (Uuid::new_v4().to_string(), Uuid::new_v4().to_string());
    let lineage = filed(&store, inner.as_ref(), &target, "target content");
    filed(&store, inner.as_ref(), &sibling, "late sibling content");
    assert_eq!(store.lineage_chain(&target).unwrap(), vec![target.clone()], "before the race: no sibling");
    *racing.race.lock().unwrap() = Some((sibling.clone(), BTreeMap::from([("lineageID".to_string(), lineage)])));
    let outcome = store.expunge_gated(&target, "alice", Some("racing expunge"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Secret, false).unwrap();
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    assert_eq!(outcome.scrubbed_ids, vec![target.clone(), sibling.clone()], "the sibling is scrubbed");
    assert!(outcome.refused_sibling_ids.is_empty());
    let row = stored_row(inner.as_ref(), &sibling);
    assert_eq!(string_value_of(row.get("content")), "", "the sibling's content is zeroed");
    assert_eq!(i64_value_of(row.get("adjectiveBitmap")) & 63, State::Tombstoned.raw_value(), "tombstoned");
}

/// LOCUSKIT_SPEC § 5 B-8b: a sibling whose id is not the hyphenated UUID form
/// (free text, 32 bare hex digits, braces, a urn prefix; the last three
/// are forms `Uuid::parse_str` takes but the hyphenated-only rule refuses)
/// is reported as refused and left byte-identical, and the target is
/// still erased. A control sibling with a UUID id is scrubbed.
#[test]
fn a_sibling_without_a_uuid_id_is_refused_and_the_target_is_still_erased() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
    let target = Uuid::new_v4().to_string();
    let lineage = filed(&store, inner.as_ref(), &target, "target content");
    let control = Uuid::new_v4().to_string();
    filed(&store, inner.as_ref(), &control, "control content");
    let joined = |id: &str, values: BTreeMap<String, TypedValue>| {
        inner.row_store().update(T_DRAWERS, values,
            &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.to_string()))).unwrap();
    };
    joined(&control, BTreeMap::from([("lineageID".to_string(), lineage.clone())]));
    let hex = Uuid::new_v4();
    let odd_ids = ["sibling-not-a-uuid".to_string(), hex.simple().to_string(),
        format!("{{{}}}", Uuid::new_v4()), format!("urn:uuid:{}", Uuid::new_v4())];
    for odd in &odd_ids {
        let filed_as = Uuid::new_v4().to_string();
        filed(&store, inner.as_ref(), &filed_as, "odd sibling content");
        joined(&filed_as, BTreeMap::from([("lineageID".to_string(), lineage.clone()),
            ("id".to_string(), TypedValue::Text(odd.clone()))]));
    }
    // An already tombstoned sibling with a non-UUID id is re-zeroed: that
    // branch needs no audit row key.
    let tombstoned_odd = "tombstoned-not-a-uuid".to_string();
    let filed_as = Uuid::new_v4().to_string();
    filed(&store, inner.as_ref(), &filed_as, "tombstoned odd content");
    joined(&filed_as, BTreeMap::from([("lineageID".to_string(), lineage.clone()),
        ("id".to_string(), TypedValue::Text(tombstoned_odd.clone())),
        ("adjectiveBitmap".to_string(), TypedValue::Bitmap(State::Tombstoned.raw_value()))]));
    let before: Vec<_> = odd_ids.iter().map(|id| stored_row(inner.as_ref(), id)).collect();

    let outcome = store.expunge_gated(&target, "alice", Some("expunge"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Secret, false).unwrap();

    let mut refused = outcome.refused_sibling_ids.clone();
    refused.sort();
    let mut expected = odd_ids.to_vec();
    expected.sort();
    assert_eq!(refused, expected, "every odd id is reported as refused");
    let mut scrubbed = outcome.scrubbed_ids.clone();
    scrubbed.sort();
    let mut want = vec![target.clone(), control.clone(), tombstoned_odd.clone()];
    want.sort();
    assert_eq!(scrubbed, want, "the target, the UUID sibling and the tombstoned odd sibling are scrubbed");
    assert_eq!(string_value_of(stored_row(inner.as_ref(), &tombstoned_odd).get("content")), "",
        "the tombstoned odd sibling is re-zeroed");
    assert_eq!(outcome.scrubbed_ids[0], target, "the target comes first");
    assert_eq!(string_value_of(stored_row(inner.as_ref(), &target).get("content")), "", "the target is erased");
    for (id, row) in odd_ids.iter().zip(before) {
        assert_eq!(stored_row(inner.as_ref(), id), row, "{id}: left byte-identical");
    }
}

/// LOCUSKIT_SPEC § 5 B-8a: a peer's write commits as the orphan seal opens its
/// transaction. The sealed `expungeOrphan` event records the bitmaps the row
/// holds at the seal, all from one read; a seal that read the row before (or
/// piecemeal) would record bitmaps the row no longer holds.
#[test]
fn the_orphan_seal_records_the_row_as_it_stands_inside_its_transaction() {
    let (inner, racing, store, id) = raced_drawer(State::Withdrawn);
    let raced = match racing.race.lock().unwrap().as_ref().unwrap().1.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(v)) => *v,
        other => panic!("{other:?}"),
    };
    store.seal_expunge_orphan_for_sweep(&id, "sweep", NOW + 1).unwrap();
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    let events = inner.audit_log().events_for_row(Uuid::parse_str(&id).unwrap()).unwrap();
    let orphan = events.iter().find(|e| e.verb == "expungeOrphan").expect("an orphan event");
    assert_eq!(orphan.after_adjective, raced, "the event records the row's bitmap at the seal");
}
