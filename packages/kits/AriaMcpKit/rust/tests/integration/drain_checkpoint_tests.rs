//! A duty drain defers the WAL checkpoint on every connection it writes through.
//!
//! The estate is opened the way `mootx01 serve` and `mootx01 drain` open it
//! (`EstateRegistry::new_sqlite_with`), so the connections under test are the
//! product's own: the estate storage (LocusKit, the Corpus and its shared
//! VectorStore) and the queue storage (the duty jobs, their replies and the
//! centroid checkpoint rows). Both logs start empty (an outside TRUNCATE
//! checkpoint), the span-encode duty is drained to settlement, and then each
//! file's WAL index header is read: its log must have grown past SQLite's
//! default 1000-page threshold with no checkpoint attempted. One commit by any
//! connection still at the default would have attempted a checkpoint (the
//! header's `nBackfillAttempted`) and restarted the log.
//!
//! The drain also counts the span debt only when a batch comes back short: a
//! batch that paid a full encoder batch subtracts what it paid from the
//! census's count instead of counting the estate again.
//!
//! The tests live in `drain_checkpoint_tests/`; `support.rs` holds the stub
//! span encoder, the fixed clock, the registry-opened estate and the
//! encode-stream drain.

mod support;
mod wal_checkpoint;
mod span_debt_census;
mod room_rollup;
mod fresh_centroids;
