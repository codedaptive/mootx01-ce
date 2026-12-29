// codechi:test rit
// A shard merge through the wrapper over a SQLite estate copies the shard's
// rows.

use std::path::PathBuf;
use std::sync::Arc;

use genius_locus_kit::derivation_sync_storage::DerivationSyncStorage;
use persistence_kit::*;
use uuid::Uuid;

use super::support::{schema, COPY_ITEMS};

/// A temp directory removed on drop, pass or fail.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("glk-derivation-sync-forward-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
    fn file(&self, name: &str) -> String { self.0.join(name).to_string_lossy().into_owned() }
}

impl Drop for TempDir {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open sqlite storage");
    storage.open(&schema()).expect("open schema");
    Arc::new(storage)
}

#[test]
fn a_merge_through_the_wrapper_copies_the_shard_rows() {
    let dir = TempDir::new();
    let shard_path = dir.file("estate.shard.sqlite");
    let shard = sqlite_at(&shard_path);
    shard.row_store().insert("items", std::collections::BTreeMap::from([
        ("id".to_string(), TypedValue::Text("a".into())),
        ("val".to_string(), TypedValue::Text("from the shard".into())),
    ])).unwrap();
    shard.close().unwrap();
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let wrapper = DerivationSyncStorage::with_source_access(estate.clone(), Arc::new(|_, _| Ok(true)));
    wrapper.merge_shard(&shard_path, &[COPY_ITEMS.to_string()])
        .unwrap_or_else(|error| panic!("the merge is forwarded to the SQLite base: {error:?}"));
    let rows = estate.row_store().query("items", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1, "the shard's row is in the estate");
    assert_eq!(rows[0].get("val"), Some(&TypedValue::Text("from the shard".into())));
    estate.close().unwrap();
}
