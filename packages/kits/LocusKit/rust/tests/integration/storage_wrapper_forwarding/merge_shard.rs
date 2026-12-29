// codechi:test zit
//! A shard merge through either wrapper over SQLite copies the shard's rows.

use std::sync::Arc;
use crate::scratch::ScratchDir;
use persistence_kit::*;
use uuid::Uuid;
use super::support::{COPY_ITEMS, schema, wrappers};

fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open sqlite storage");
    storage.open(&schema()).expect("open schema");
    Arc::new(storage)
}

#[test]
fn a_merge_through_either_wrapper_copies_the_shard_rows() {
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        let dir = ScratchDir::new("storage-wrapper");
        let shard_path = dir.file("estate.shard.sqlite");
        let shard = sqlite_at(&shard_path);
        shard.row_store().insert("items", std::collections::BTreeMap::from([
            ("id".to_string(), TypedValue::Text("a".into())),
            ("val".to_string(), TypedValue::Text("from the shard".into())),
        ])).unwrap();
        shard.close().unwrap();
        let estate = sqlite_at(&dir.file("estate.sqlite"));
        let (_, wrapper) = wrappers(&estate).into_iter().find(|(n, _)| *n == name).unwrap();
        wrapper.merge_shard(&shard_path, &[COPY_ITEMS.to_string()])
            .unwrap_or_else(|error| panic!("{name}: the merge is forwarded: {error:?}"));
        let rows = estate.row_store().query("items", None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1, "{name}: the shard's row is in the estate");
        assert_eq!(rows[0].get("val"), Some(&TypedValue::Text("from the shard".into())), "{name}");
        estate.close().unwrap();
    }
}
