//! A span drain writes past SQLite's default checkpoint threshold on both the
//! estate and queue logs without attempting a checkpoint.

use genius_locus_kit::brain::duty_queue::DutyKind;

use super::support::{open_estate, NOW};

/// The WAL index header of `db`'s `-shm` file: (mxFrame, nBackfill,
/// nBackfillAttempted). Offsets are SQLite's wal-index layout: the first
/// header copy holds mxFrame at byte 16; the checkpoint info that follows the
/// two 48-byte header copies holds nBackfill at 96 and nBackfillAttempted at
/// 128. Native byte order.
fn wal_index(db: &std::path::Path) -> (u32, u32, u32) {
    let shm = std::fs::read(format!("{}-shm", db.display())).expect("-shm exists while the estate is open");
    let word = |at: usize| u32::from_ne_bytes(shm[at..at + 4].try_into().unwrap());
    (word(16), word(96), word(128))
}

// 88 drawers in 2-drawer encoder batches push both WAL logs past the 1,000-frame default threshold.
#[test]
fn a_span_drain_never_checkpoints_at_the_default_threshold() {
    // The queue log binds: it grows with each drain batch (about 26 frames a batch here), while
    // the estate log grows with the drawers paid, so small batches reach the threshold with few
    // drawers. Measured at 44 batches of 2: 1,152 queue frames (15% headroom) and 1,761 estate
    // frames; 42 batches left about 10%.
    // 44 batches stay well under the loop's 64-batch cap.
    let (dir, registry) = open_estate(88);
    let estate_path = dir.join("estate.sqlite");
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    coord.provision_encoder_batch(&handle, 2).unwrap();
    assert!(coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap(), "span debt is owed");

    // Both logs start empty, so every frame counted below is the drain's.
    // The queue file is the estate's sibling: `<stem>.queue.sqlite`.
    let queue_path = dir.join("estate.queue.sqlite");
    for db in [&estate_path, &queue_path] {
        let outside = persistence_kit::sqlite_open_v2(db, rusqlite::OpenFlags::default())
            .expect("SQLite initialization refused for the outside checkpoint connection")
            .unwrap();
        let busy: i64 = outside.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0)).unwrap();
        assert_eq!(busy, 0, "{}: nothing pins the log before the drain", db.display());
        assert_eq!(wal_index(db).0, 0, "{}: the log starts empty", db.display());
    }

    let mut batches = 0;
    loop {
        let report = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
        batches += 1;
        if report.remaining_debt == 0 || batches == 64 { break; }
        coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
    }
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW).unwrap(), 0, "the drain settled in {batches} batches");
    for db in [&estate_path, &queue_path] {
        let (frames, backfilled, attempted) = wal_index(db);
        assert!(frames > 1_000, "{}: the drain wrote {frames} frames, too few to cross the default threshold", db.display());
        assert_eq!((backfilled, attempted), (0, 0),
            "{}: a commit checkpointed {frames} frames at the default threshold during the drain", db.display());
    }
    drop(coord);
    drop(registry);
}
