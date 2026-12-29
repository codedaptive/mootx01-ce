// codechi:test zut
use std::collections::BTreeMap;

use locus_kit::drawer_store::DrawerStore;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

use super::support::{corrupt_debt_fixture, make_id, new_store, sample_drawer, NOW, TEST_ACTOR};

#[test]
fn subject_debt_count_matches_batches_after_flagging() {
    let (_, store, _, good_ids) = corrupt_debt_fixture();
    let pipelines = vec!["minillm-v1".to_string()];
    assert_eq!(store.count_subject_debt_for_producer(&pipelines, Some("minillm-v2")).unwrap(), 43);
    let first = store.subject_debt_batch_for_producer(2, &pipelines, Some("minillm-v2")).unwrap();
    assert_eq!(first.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), good_ids[..2]);
    let count = store.count_subject_debt_for_producer(&pipelines, Some("minillm-v2")).unwrap();
    let mut drained = 0;
    loop {
        let batch = store.subject_debt_batch_for_producer(2, &pipelines, Some("minillm-v2")).unwrap();
        if batch.is_empty() { break; }
        drained += batch.len();
        for drawer in batch {
            store.set_subject_representation(&drawer.id, "A subject", "minillm-v2", NOW + 1, TEST_ACTOR, None).unwrap();
        }
    }
    assert_eq!(count, 3);
    assert_eq!(drained, count);
    assert_eq!(store.count_subject_debt_for_producer(&pipelines, Some("minillm-v2")).unwrap(), 0);
}

#[test]
fn subject_debt_content_write_clears_not_subject() {
    let store = new_store();
    let id = make_id();
    store.add_drawer(&sample_drawer(&id), NOW).unwrap();
    let storage = store.storage().unwrap();
    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone()));
    let row = storage.row_store().query("drawers", Some(&predicate), &[], None, None).unwrap().remove(0);
    let bits = match row.get("operationalBitmap").unwrap() { TypedValue::Bitmap(v) | TypedValue::Int(v) => *v, v => panic!("{v:?}") };
    storage.row_store().update("drawers", BTreeMap::from([("operationalBitmap".into(), TypedValue::Bitmap(bits | (1i64 << 32)))]), &predicate).unwrap();
    assert_eq!(store.count_subject_debt_for_producer(&[], None).unwrap(), 0);
    store.set_subject_representation(&id, "A subject", "minillm-v2", NOW, TEST_ACTOR, None).unwrap();
    assert_eq!(store.update_dataset_content(&id, "new content", NOW + 1).unwrap(), 1);
    let updated = store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(updated.operational_bitmap & (1i64 << 32), 0);
    assert_eq!((updated.subject, updated.subject_pipeline_version, updated.subject_at), (None, None, None));
    assert_eq!(updated.content, "new content");
    assert_eq!(store.count_subject_debt_for_producer(&[], None).unwrap(), 1);
    assert_eq!(store.subject_debt_batch_for_producer(1, &[], None).unwrap()[0].id, id);
}
