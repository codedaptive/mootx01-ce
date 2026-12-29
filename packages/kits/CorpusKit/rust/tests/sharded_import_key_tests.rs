// codechi:test rit
//! sharded_import_key_tests.rs — the 1.0 `Corpus` sharded import keys its
//! postings shards as the estate is keyed.
//!
//! On a SQLite estate `Corpus::ingest_batch_import` writes each worker's BM25
//! postings into a private shard file and the estate storage merges it with
//! `Storage::merge_shard`, which attaches the shard under the estate
//! configuration's whole-file key. A shard keyed any other way cannot be read
//! by the merge, so the import must key it from the same configuration
//! (`persistence_kit::SqliteShard`). The estates here carry an explicit
//! FullDatabase key with no install `db.key`, or the install `db.key` the
//! storage adopts at open; a plaintext estate is the control.

use corpus_kit::{Corpus, EmbeddingModelConfig};
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, SqliteStorage, Storage,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::serial::shared_lock;

/// RAII temp-dir cleanup.
struct TempDir(std::path::PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn estate(encryption: EstateEncryptionConfig) -> (Arc<dyn Storage>, TempDir) {
    let dir = std::env::temp_dir().join(format!("sharded-import-key-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    config.encryption_config = encryption;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
    (storage, TempDir(dir))
}

/// Import 40 documents, read three back by keyword, and check the shards are gone. Holds the
/// shared lock: the import writes chunks through the telemetry-emitting bundle insert.
fn import_and_query(storage: Arc<dyn Storage>, dir: &std::path::Path) {
    let _guard = shared_lock();
    let corpus = Corpus::open(storage, EmbeddingModelConfig::Deterministic).expect("open corpus");
    let items: Vec<(String, String, i64)> = (0..40)
        .map(|n| (format!("shard keyed document number {n} quokka{n}"), format!("drawer-{n}"), 1_000))
        .collect();
    corpus.ingest_batch_import(&items).expect("sharded import merges its shards");
    for n in [0usize, 17, 39] {
        let hits = corpus.bm25_top_k_by_source(&format!("quokka{n}"), 3).expect("keyword recall");
        assert_eq!(
            hits.first().map(|(id, _)| id.as_str()),
            Some(format!("drawer-{n}").as_str()),
            "document {n} must be keyword-indexed through the merged shard"
        );
    }
    let leftovers: Vec<String> = std::fs::read_dir(dir)
        .expect("read estate dir")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("import-shard-"))
        .collect();
    assert!(leftovers.is_empty(), "merged shards are removed: {leftovers:?}");
}

#[test]
fn sharded_import_merges_on_an_estate_with_an_explicit_whole_file_key() {
    let (storage, dir) = estate(EstateEncryptionConfig::full_database_with_key(vec![7u8; 32]));
    import_and_query(storage, &dir.0);
}

#[test]
fn sharded_import_merges_on_an_estate_keyed_by_the_install_key() {
    let dir = std::env::temp_dir().join(format!("sharded-import-key-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let guard = TempDir(dir.clone());
    let backup = persistence_kit::InstallKeyBackup::Directory(dir.join("key-backup"));
    persistence_kit::ensure_install_key(&dir, &backup).expect("install key");
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    )
    .with_install_key_backup(backup);
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
    import_and_query(storage, &guard.0);
}

#[test]
fn sharded_import_merges_on_a_plaintext_estate() {
    let (storage, dir) = estate(EstateEncryptionConfig::plaintext());
    import_and_query(storage, &dir.0);
}
