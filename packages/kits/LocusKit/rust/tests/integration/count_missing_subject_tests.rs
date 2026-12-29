// codechi:test zit
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::types::TypedValue;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use std::collections::BTreeMap;
use crate::scratch::ScratchDir;
use crate::subject_drawer_support::*;

#[test]
fn count_missing_subject_semantics() {
    let store = new_store();
    let (i1, i2, i3, i4) = (make_id(), make_id(), make_id(), make_id());
    for id in [&i1, &i2, &i3, &i4] {
        store.add_drawer(&sample_drawer(id), NOW).expect("add");
    }
    store
        .set_subject_representation(&i2, "Current-contract subject.", MINILLM_V1, NOW + 100, TEST_ACTOR, None)
        .expect("set d2");
    store
        .set_subject_representation(&i3, "Stale-contract subject.", "ai-v0-legacy", NOW + 100, TEST_ACTOR, None)
        .expect("set d3");
    store
        .expunge_gated(&i4, "test", None, NOW + 200, false, AdjectiveSensitivity::Secret, false)
        .expect("expunge d4");

    let missing = store
        .count_missing_subject(MINILLM_V1)
        .expect("count missing");
    assert_eq!(missing, 2);
}

const NULL_VERSION_SUBJECT: &str = "Subject written with no pipeline version.";

fn subject_without_version(id: &str) -> Drawer {
    let mut d = sample_drawer(id);
    d.subject = Some(NULL_VERSION_SUBJECT.to_string());
    d
}

fn assert_null_version_is_debt<S: DrawerStore>(store: &S) {
    let storage = store.storage().expect("storage must be available");
    let by_id = |id: &str| StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string()));
    let missing = |producer: &str| store.count_missing_subject(producer).expect("count_missing_subject");

    let target = make_id();
    store.add_drawer(&subject_without_version(&target), NOW).expect("add target");
    let loaded = store.get_drawer(&target).expect("get_drawer").expect("fixture row must exist");
    assert_eq!(loaded.subject.as_deref(), Some(NULL_VERSION_SUBJECT), "fixture: subject persisted");
    assert!(loaded.subject_pipeline_version.is_none(), "fixture: pipeline version persisted as NULL");
    assert_eq!(missing(AI_V1), 1, "a NULL pipeline version is debt for ai-v1");
    assert_eq!(missing(MINILLM_V1), 1, "a NULL pipeline version is debt for minillm-v1");

    let mut at_version = sample_drawer(&make_id());
    at_version.subject = Some("Current-contract subject.".to_string());
    at_version.subject_pipeline_version = Some(MINILLM_V1.to_string());
    store.add_drawer(&at_version, NOW).expect("add matching-version row");
    assert_eq!(missing(MINILLM_V1), 1, "a matching producer excludes its row");

    let mut tombstoned = subject_without_version(&make_id());
    tombstoned.tombstoned_at = Some(NOW + 150);
    store.add_drawer(&tombstoned, NOW).expect("add tombstoned row");
    assert_eq!(missing(MINILLM_V1), 1, "a tombstoned row with content excludes");

    let emptied = make_id();
    store.add_drawer(&subject_without_version(&emptied), NOW).expect("add emptied row");
    let blanked = storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([("content".to_string(), TypedValue::Text(String::new()))]),
            &by_id(&emptied),
        )
        .expect("blank content in storage");
    assert_eq!(blanked, 1, "exactly the emptied row was blanked");
    assert_eq!(missing(MINILLM_V1), 1, "a live row with empty content excludes");

    let not_subject = make_id();
    store.add_drawer(&sample_drawer(&not_subject), NOW).expect("add not-subject row");
    let bits = store.get_drawer(&not_subject).expect("get_drawer").expect("not-subject row must exist").operational_bitmap;
    let marked = storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(bits | (1i64 << 32)))]),
            &by_id(&not_subject),
        )
        .expect("mark not subject in storage");
    assert_eq!(marked, 1, "exactly the not-subject row was marked");
    assert_eq!(missing(MINILLM_V1), 1, "a not-subject row is debt for no producer");

    store.add_drawer(&sample_drawer(&make_id()), NOW).expect("add missing-subject row");
    let mut stale = sample_drawer(&make_id());
    stale.subject = Some("Stale-contract subject.".to_string());
    stale.subject_pipeline_version = Some("ai-v0-legacy".to_string());
    store.add_drawer(&stale, NOW).expect("add stale row");
    assert_eq!(missing(MINILLM_V1), 3, "target + missing subject + stale version");
}

#[test]
fn count_missing_subject_null_version_sqlite() {
    let scratch = ScratchDir::new("subject-null-version");
    let store = SqliteDrawerStore::from_path(&scratch.file("subject_null_version.db"), NOW, None, 5.0)
        .expect("sqlite store");
    assert_null_version_is_debt(&store);
}

#[test]
fn count_missing_subject_null_version_in_memory() {
    assert_null_version_is_debt(&new_store());
}
