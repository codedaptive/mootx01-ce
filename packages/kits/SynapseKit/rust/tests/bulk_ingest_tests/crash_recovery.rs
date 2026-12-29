// codechi:test zit
//! A crash before the flush recovers from the table.

use super::*;

// ── (c) Crash-safety: drop before flush, reopen → rebuild from table ─────────

#[test]
fn crash_before_flush_recovers_from_table() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let n = 200usize;

    // Session 1: deferred single-add writes, DROP without flush (crash).
    {
        let storage = sqlite_storage(&db.to_string_lossy());
        open_schema(&storage);
        let store = VectorStore::new(storage, Some(side.clone()));
        for i in 0..n {
            store
                .add_vector(&format!("chunk-{i}"), &engram(i), "minilm", "1.0.0", FILED_AT)
                .expect("add_vector");
        }
        // No flush — sidecar on disk is stale (absent or short).
    }

    // Session 2: reopen. The table is durable; the resident index must
    // rebuild from it because the sidecar live-count disagrees.
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let reopened = VectorStore::new(storage, Some(side.clone()));

    let m = reopened.find_nearest(&engram(123), "minilm", 1).expect("find");
    assert_eq!(m.first().map(|x| x.item_id.as_str()), Some("chunk-123"));
    assert_eq!(m.first().map(|x| x.distance), Some(0));
    assert!(
        reopened.sidecar_rebuild_count() >= 1,
        "stale sidecar must trigger a table rebuild; got {}",
        reopened.sidecar_rebuild_count()
    );

    let mut found = 0usize;
    for i in 0..n {
        let r = reopened.find_nearest(&engram(i), "minilm", 1).expect("find");
        if r.first().map(|x| x.item_id.as_str()) == Some(format!("chunk-{i}").as_str())
            && r.first().map(|x| x.distance) == Some(0)
        {
            found += 1;
        }
    }
    assert_eq!(found, n, "recovered {found}/{n} rows from the table");
}
