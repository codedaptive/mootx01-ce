use persistence_kit::pg_test_support::TestDatabase;
use super::support::*;
use super::support_catalog::*;

#[test]
fn archive_is_idempotent() {
    let Some(db) = TestDatabase::from_env("archive_is_idempotent") else {
        return;
    };
    let mut c = raw(&db);
    create_items(&mut c, OLD_FORM_SIMPLE, &["alpha", "beta"]);

    let first = archive(&db);
    assert!(!first.is_empty(), "the first run moves the schema's relations");
    let manifest_before = manifest_rows(&mut c);
    let items = archived_name(&mut c, OLD_FORM_SIMPLE, "items");

    let second = archive(&db);

    assert!(second.is_empty(), "a second run moves nothing: {second:?}");
    assert_eq!(manifest_rows(&mut c), manifest_before, "the manifest is unchanged");
    assert_eq!(
        rows(&mut c, &format!("SELECT \"label\" FROM {} ORDER BY \"label\"", in_archive(&items))),
        ["alpha", "beta"],
        "the archived rows are still there",
    );
}
