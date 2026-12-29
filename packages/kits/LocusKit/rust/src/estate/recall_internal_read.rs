/// Which internal read inside `recall`/`live_rows` a forced fault targets.
/// Each variant maps 1:1 to a degraded-stage string so a force-test can
/// drive each internal-read failure path independently. The `u8`
/// discriminants are the values stored in the `AtomicU8` seam (0 is
/// reserved for "no fault").
#[cfg(any(test, feature = "test-seams"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RecallInternalRead {
    /// The bounded corpus scan (`all_drawers_bounded*`) — non-pruning path.
    LiveRows = 1,
    /// The room-fingerprint enumeration (`room_level_fingerprints`) —
    /// fingerprint-pruning path.
    RoomFingerprints = 2,
    /// A surviving room's drawer read (`drawers_in_wing_room`) —
    /// fingerprint-pruning path.
    RoomDrawerRead = 3,
    /// `BitmapEvaluator::evaluate`.
    BitmapEval = 4,
    /// The opt-in recall-trace WRITE (`store.insert_recall_traces`). Unlike the
    /// read variants, this fault fires AFTER reads + eval succeed, so a forced
    /// `TraceWrite` yields a populated result WITH the `recall.trace_write_failed`
    /// stage — proving recall stays non-throwing while a lost trace is observable.
    TraceWrite = 5,
}
