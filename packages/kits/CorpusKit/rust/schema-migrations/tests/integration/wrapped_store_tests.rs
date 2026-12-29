use crate::support::{legacy_v3, raw_estate_connection, schema_test_storage, sqlite_rows, version};
use crate::upgrade_support::upgrade;
use corpus_kit::CorpusInboundSyncStorage;
use persistence_kit::Storage;
use std::sync::Arc;

#[test]
fn wrapped_store_migrates_like_its_base() {
    let upgraded = [false, true].map(|wrapped| {
        let (scratch, base) = schema_test_storage("wrapped");
        legacy_v3(base.as_ref(), true);
        let target: Arc<dyn Storage> = if wrapped {
            Arc::new(CorpusInboundSyncStorage::new(Arc::clone(&base)))
        } else {
            Arc::clone(&base)
        };
        upgrade(target).unwrap();
        assert_eq!(version(base.as_ref(), "CorpusKit"), 5, "wrapped: {wrapped}");
        let conn = raw_estate_connection(&scratch, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY);
        (
            sqlite_rows(&conn, "SELECT type, name, sql FROM sqlite_master ORDER BY type, name"),
            sqlite_rows(&conn, "SELECT * FROM chunks ORDER BY source_id"),
        )
    });
    assert_eq!(upgraded[0].1.len(), 2);
    assert_eq!(upgraded[0], upgraded[1]);
}
