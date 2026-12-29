// codechi:test zit
use super::*;

// a file-backed (SQLite) estate persists the Corpus
// ingest queue to a per-estate SQLite file BESIDE the estate — not a plaintext
// maildir. The sibling filename is `<estate-stem>.queue.sqlite` so two estates
// in the same directory never share a queue (cross-estate isolation). Proven by:
//   1. `<estate-stem>.queue.sqlite` appears as a regular FILE beside the estate db.
//   2. No `corpus_ingest_queue/` maildir is created.
//   3. The enqueued document is searchable via the per-estate queue path.
#[test]
fn ingest_queue_is_durable_for_sqlite_estate() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = Arc::new(
        Corpus::open(storage_at(&path), EmbeddingModelConfig::Deterministic)
            .expect("Corpus::open must succeed"),
    );
    corpus
        .enqueue_ingest(
            "durable queue content survives restart",
            "doc-queue",
            NOW_MILLIS,
        )
        .expect("enqueue_ingest");
    corpus.await_ingest_drain().expect("await_ingest_drain");

    // Derive the per-estate sibling path the same way EstateConfiguration does:
    // <dir>/<estate-stem>.queue.sqlite — guarantees cross-estate isolation.
    let estate_path = std::path::Path::new(&path);
    let stem = estate_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let sibling_filename = format!("{}.queue.sqlite", stem);
    let queue_sibling = estate_path
        .parent()
        .map(|p| p.join(&sibling_filename))
        .unwrap_or_else(|| std::path::PathBuf::from(&sibling_filename));

    assert!(
        queue_sibling.is_file(),
        "{} must exist as a regular file beside the estate db (T4 per-estate isolation)",
        sibling_filename
    );

    // The plaintext maildir must NOT exist.
    let mut old_maildir = std::path::PathBuf::from(&path);
    old_maildir.pop();
    old_maildir.push("corpus_ingest_queue");
    assert!(
        !old_maildir.exists(),
        "corpus_ingest_queue/ maildir must NOT exist (old FilesystemBackend path is gone in T4)"
    );

    // The enqueued document is searchable via the per-estate queue path.
    let results = corpus
        .recall("durable queue", 5, NOW_MILLIS)
        .expect("recall");
    assert!(!results.is_empty());

}
