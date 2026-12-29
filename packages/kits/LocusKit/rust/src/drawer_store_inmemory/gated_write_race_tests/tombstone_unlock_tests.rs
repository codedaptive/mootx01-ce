// codechi:test rit
//! Tombstone skips targets and siblings above the unlock or outside the exportable-only posture.
//! It stays over 150 lines: one behaviour's tests, under 300 (small-files rule 4).
use super::*;

/// LOCUSKIT_SPEC § B-8c: a target stored at the off-tier
/// raw 40 reads up as Secret, so a caller unlocked to Elevated skips it:
/// zero tombstoned, one skipped, no error, the row byte-identical. The
/// downward decode also fails closed to Secret for raw 40, so this case
/// does not separate the two decodes.
#[test]
fn tombstone_skips_an_off_tier_target_above_the_unlock() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "off-tier content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    inner.row_store().update(T_DRAWERS, BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(40 << 6))]),
        &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.clone()))).unwrap();
    let before = stored_row(inner.as_ref(), &id);

    let outcome = store.expunge_gated(&id, "alice", Some("off-tier"), NOW + 1, false,
        crate::adjectives::AdjectiveSensitivity::Elevated, false).expect("a skip is not an error");
    assert_eq!(outcome.skipped_above_unlock, 1, "the target is counted");
    assert!(outcome.scrubbed_ids.is_empty(), "nothing tombstoned");
    assert!(outcome.refused_sibling_ids.is_empty(), "a skipped record is never named");
    assert!(outcome.event.is_none(), "no event was produced");
    assert_eq!(stored_row(inner.as_ref(), &id), before, "left byte-identical");
}

/// LOCUSKIT_SPEC § B-8c: a peer raises the target to Secret as the
/// tombstone opens its transaction (the store's own transaction stages the
/// race). The check reads the tier inside that transaction, so it sees
/// Secret and skips the target.
#[test]
fn tombstone_skips_a_target_raised_to_secret_as_it_opens() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let racing = Arc::new(RacingStorage { inner: inner.clone(), race: Mutex::new(None) });
    let store = InMemoryDrawerStore::with_dyn_storage(racing.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "raced content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    let adjective = i64_value_of(stored_row(inner.as_ref(), &id).get("adjectiveBitmap"));
    let raised = bit_field::write_field(crate::adjectives::AdjectiveSensitivity::Secret.raw_value(), adjective, 6, 6);
    *racing.race.lock().unwrap() = Some((id.clone(), BTreeMap::from([(
        "adjectiveBitmap".to_string(), TypedValue::Bitmap(raised))])));

    let outcome = store.expunge_gated(&id, "alice", Some("racing tombstone"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Elevated, false).expect("a skip is not an error");
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    assert_eq!(outcome.skipped_above_unlock, 1);
    assert!(outcome.scrubbed_ids.is_empty());
    let row = stored_row(inner.as_ref(), &id);
    assert_eq!(string_value_of(row.get("content")), "raced content", "content kept");
    assert_eq!(i64_value_of(row.get("adjectiveBitmap")), raised, "still Secret, not tombstoned");
}

/// LOCUSKIT_SPEC § B-8c: a sibling above the unlock is skipped and counted,
/// never named, and the target within the unlock is still tombstoned.
#[test]
fn tombstone_skips_and_counts_a_sibling_above_the_unlock() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
    let target = Uuid::new_v4().to_string();
    let sibling = Uuid::new_v4().to_string();
    let mut t = Drawer::new(&target, "target content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    t.udc_code = "001".to_string();
    store.add_drawer(&t, NOW).unwrap();
    let mut s = Drawer::new(&sibling, "restricted sibling content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    s.udc_code = "001".to_string();
    s.lineage_id = t.lineage_id;
    store.add_drawer(&s, NOW).unwrap();
    inner.row_store().update(T_DRAWERS, BTreeMap::from([("adjectiveBitmap".to_string(),
            TypedValue::Bitmap(crate::adjectives::AdjectiveSensitivity::Restricted.raw_value() << 6))]),
        &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(sibling.clone()))).unwrap();
    let sibling_before = stored_row(inner.as_ref(), &sibling);

    let outcome = store.expunge_gated(&target, "alice", Some("cascade"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Elevated, false).unwrap();
    assert_eq!(outcome.scrubbed_ids, vec![target.clone()], "the target is tombstoned");
    assert_eq!(outcome.skipped_above_unlock, 1, "the sibling is counted");
    assert!(outcome.refused_sibling_ids.is_empty(), "a skipped sibling is never named");
    assert_eq!(string_value_of(stored_row(inner.as_ref(), &target).get("content")), "", "target zeroed");
    assert_eq!(stored_row(inner.as_ref(), &sibling), sibling_before, "the sibling is byte-identical");
}

/// LOCUSKIT_SPEC § B-8c: the unlock check runs before S-3. An accepted
/// target above the unlock is skipped and counted, never refused with the
/// S-3 discipline violation; within the unlock S-3 still refuses it.
#[test]
fn tombstone_checks_the_unlock_before_s3() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "accepted restricted content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    let accepted_restricted = State::Accepted.raw_value()
        | (crate::adjectives::AdjectiveSensitivity::Restricted.raw_value() << 6);
    inner.row_store().update(T_DRAWERS, BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(accepted_restricted))]),
        &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.clone()))).unwrap();

    let outcome = store.expunge_gated(&id, "alice", Some("order"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Elevated, false).expect("a skip is not an error");
    assert_eq!(outcome.skipped_above_unlock, 1);
    assert!(outcome.scrubbed_ids.is_empty());
    match store.expunge_gated(&id, "alice", Some("order"), NOW + 2, true,
        crate::adjectives::AdjectiveSensitivity::Secret, false) {
        Err(LocusKitError::DisciplineViolation { .. }) => {}
        other => panic!("within the unlock, S-3 must refuse: {other:?}"),
    }
}

/// LOCUSKIT_SPEC § B-8c: the exportable-only posture is part of the
/// unlock. A private lineage sibling of a public target is skipped and
/// counted in `skipped_not_exportable`, never named, and left
/// byte-identical, while the target is tombstoned; without the posture the
/// same sibling is tombstoned.
#[test]
fn tombstone_skips_a_non_public_sibling_under_exportable_only() {
    for exportable_only in [true, false] {
        let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
        let target = Uuid::new_v4().to_string();
        let sibling = Uuid::new_v4().to_string();
        let mut t = Drawer::new(&target, "public target content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
        t.udc_code = "001".to_string();
        t.adjective_bitmap = PUBLIC_EXPORTABILITY;
        store.add_drawer(&t, NOW).unwrap();
        let mut s = Drawer::new(&sibling, "private sibling content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
        s.udc_code = "001".to_string();
        s.lineage_id = t.lineage_id;
        store.add_drawer(&s, NOW).unwrap();
        let sibling_before = stored_row(inner.as_ref(), &sibling);

        let outcome = store.expunge_gated(&target, "alice", Some("exportable-only cascade"), NOW + 1, true,
            crate::adjectives::AdjectiveSensitivity::Secret, exportable_only).unwrap();
        assert!(outcome.refused_sibling_ids.is_empty(), "a skipped sibling is never named");
        assert_eq!(outcome.skipped_above_unlock, 0);
        assert_eq!(string_value_of(stored_row(inner.as_ref(), &target).get("content")), "", "target zeroed");
        if exportable_only {
            assert_eq!(outcome.scrubbed_ids, vec![target.clone()], "only the target is tombstoned");
            assert_eq!(outcome.skipped_not_exportable, 1, "the private sibling is counted");
            assert_eq!(stored_row(inner.as_ref(), &sibling), sibling_before, "the private sibling is byte-identical");
        } else {
            assert_eq!(outcome.scrubbed_ids, vec![target.clone(), sibling.clone()], "without the posture the sibling goes too");
            assert_eq!(outcome.skipped_not_exportable, 0);
        }
    }
}

/// LOCUSKIT_SPEC § B-8c: the exportable-only skip runs
/// before the S-3 refusal and fails closed on an off-scale exportability
/// raw. Under the posture an ever-accepted private sibling is counted in
/// `skipped_not_exportable`, never named in `refused_sibling_ids`, and a
/// sibling at the off-scale raw 40 (bits 12-17) is skipped as not public.
#[test]
fn tombstone_exportable_only_skip_precedes_s3_and_fails_closed() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
    let target = Uuid::new_v4().to_string();
    let mut t = Drawer::new(&target, "public target content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    t.udc_code = "001".to_string();
    t.adjective_bitmap = PUBLIC_EXPORTABILITY;
    store.add_drawer(&t, NOW).unwrap();
    let mut siblings = Vec::new();
    for (content, adjective) in [("ever-accepted private sibling", State::Accepted.raw_value()),
                                 ("off-scale exportability sibling", 40_i64 << 12)] {
        let id = Uuid::new_v4().to_string();
        let mut s = Drawer::new(&id, content, &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
        s.udc_code = "001".to_string();
        s.lineage_id = t.lineage_id;
        store.add_drawer(&s, NOW).unwrap();
        inner.row_store().update(T_DRAWERS, BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective))]),
            &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.clone()))).unwrap();
        let before = stored_row(inner.as_ref(), &id);
        siblings.push((id, before));
    }

    let outcome = store.expunge_gated(&target, "alice", Some("exportable-only order"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Secret, true).unwrap();
    assert!(outcome.refused_sibling_ids.is_empty(), "a skipped sibling is never named, even when ever accepted");
    assert_eq!(outcome.skipped_not_exportable, 2);
    assert_eq!(outcome.scrubbed_ids, vec![target.clone()]);
    for (id, before) in &siblings {
        assert_eq!(&stored_row(inner.as_ref(), id), before, "{id} is byte-identical");
    }
}

/// LOCUSKIT_SPEC § B-8c: a private target under the exportable-only
/// posture is skipped inside the transaction: nothing written,
/// `skipped_not_exportable` 1, no event.
#[test]
fn tombstone_skips_a_non_public_target_under_exportable_only() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(inner.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "private target content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    let before = stored_row(inner.as_ref(), &id);

    let outcome = store.expunge_gated(&id, "alice", Some("exportable-only target"), NOW + 1, false,
        crate::adjectives::AdjectiveSensitivity::Secret, true).expect("a skip is not an error");
    assert_eq!(outcome.skipped_not_exportable, 1);
    assert_eq!(outcome.skipped_above_unlock, 0);
    assert!(outcome.scrubbed_ids.is_empty());
    assert!(outcome.event.is_none());
    assert_eq!(stored_row(inner.as_ref(), &id), before, "left byte-identical");
}
