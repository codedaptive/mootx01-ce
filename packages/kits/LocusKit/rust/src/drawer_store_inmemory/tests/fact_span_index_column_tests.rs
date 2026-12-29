// codechi:test rit
//! The content-derived `ssc_facts` column and the span-index bit (27): written, read back and cleared with content.
use super::*;

// -----------------------------------------------------------------
// Content-derived columns and the span index bit (Encoder Rerank
// Program).
// -----------------------------------------------------------------

/// A fresh row carries no facts and bit 27 clear: it is span-index debt.
#[test]
fn fresh_row_has_no_facts_and_is_span_index_debt() {
    let store = open_store();
    let d = sample_drawer("dr1", "w", "k", "some content");
    store.add_drawer(&d, NOW).unwrap();
    let loaded = store.get_drawer(&d.id).unwrap().unwrap();
    assert!(loaded.ssc_facts.is_none());
    assert!(!loaded.is_span_indexed());
    assert_eq!(store.count_span_index_debt().unwrap(), 1);
    let debt = store.span_index_debt_batch(10, None).unwrap();
    assert_eq!(debt.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec![d.id.as_str()]);
}

/// set_ssc_facts writes the column; set_span_indexed_at sets bit 27 once
/// and leaves the debt queue. Failure mode: a port that stores facts
/// but never clears them, or that sets a different bit.
#[test]
fn ssc_facts_and_span_index_write_and_read_back() {
    let store = open_store();
    let d = sample_drawer("dr2", "w", "k", "meeting moved thursday");
    store.add_drawer(&d, NOW).unwrap();
    assert_eq!(store.set_ssc_facts(&d.id, Some("kind: meeting, when: thursday"), NOW).unwrap(), 1);
    assert_eq!(store.set_span_indexed_at(&d.id, NOW).unwrap(), 1);
    assert_eq!(store.set_span_indexed_at(&d.id, NOW).unwrap(), 0, "already set: no write");
    let loaded = store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(loaded.ssc_facts.as_deref(), Some("kind: meeting, when: thursday"));
    assert!(loaded.is_span_indexed());
    assert_eq!(loaded.operational_bitmap & DrawerFeatureFlags::SPAN_INDEXED, 1 << 27);
    assert_eq!(store.count_span_index_debt().unwrap(), 0);
    // Content and lifecycle untouched by derived-column writes.
    assert_eq!(loaded.content, "meeting moved thursday");
    assert!(loaded.tombstoned_at.is_none());
    // Clearing the facts is an explicit None write.
    assert_eq!(store.set_ssc_facts(&d.id, None, NOW).unwrap(), 1);
    assert!(store.get_drawer(&d.id).unwrap().unwrap().ssc_facts.is_none());
    assert!(store.set_ssc_facts(&d.id, Some(""), NOW).is_err(), "empty facts are a caller bug");
    assert_eq!(
        store.set_ssc_facts("99999999-9999-4999-8999-999999999999", Some("x"), NOW).unwrap(),
        0
    );
}

/// Expunge scrubs ssc_facts and clears bit 27 with the content: the
/// facts are content-derived text and the span rows describe erased
/// content (SPEC §2 destruction contract).
#[test]
fn expunge_clears_facts_and_span_index_with_content() {
    let store = open_store();
    let d = sample_drawer("dr4", "w", "k", "derivable content");
    store.add_drawer(&d, NOW).unwrap();
    store.set_ssc_facts(&d.id, Some("kind: note"), NOW).unwrap();
    store.set_span_indexed_at(&d.id, NOW).unwrap();
    store.set_facts_extracted_at(&d.id, NOW).unwrap();
    store
        .expunge_gated(&d.id, "alice", Some("erasure covers derived columns"), NOW + 500, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
        .unwrap();
    let after = store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.content, "");
    assert!(after.ssc_facts.is_none());
    assert!(!after.is_span_indexed(), "bit 27 must clear with the content");
    assert!(!after.are_facts_extracted(), "bit 28 must clear with the content");
}

/// The shared content-write helper NULLs ssc_facts alongside the
/// subject trio, so every content write path clears it.
#[test]
fn content_write_helper_clears_facts() {
    let store = open_store();
    let d = sample_drawer("dr5", "w", "k", "{\"orig\":true}");
    store.add_drawer(&d, NOW).unwrap();
    store.set_ssc_facts(&d.id, Some("kind: dataset"), NOW).unwrap();
    let row_store = store.storage().row_store();
    let mut values = BTreeMap::new();
    values.insert(
        "content".to_string(),
        TypedValue::Text("{\"patched\":true}".to_string()),
    );
    insert_cleared_representation(&mut values);
    row_store
        .update(
            T_DRAWERS,
            values,
            &StoragePredicate::Eq(
                Column::new(T_DRAWERS, "id"),
                TypedValue::Text(d.id.clone()),
            ),
        )
        .unwrap();
    let after = store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.content, "{\"patched\":true}");
    assert!(after.ssc_facts.is_none());
    assert!(after.subject.is_none());
}
