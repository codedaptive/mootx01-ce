// Integration tests for the _fed_pending_skew pending-queue.
//
// Five scenarios:
//
//   1. hold_then_replay_after_version_bump — future-schema record held
//      during pull, then replayed automatically on re-enable when the
//      local schema version advances to match.
//
//   2. downgrade_rejected — a record from a sender at a schema version
//      BELOW the receiver's is treated as a conflict, not held.
//
//   3. cap_eviction — when >512 records are enqueued, the oldest entries
//      are evicted so the queue stays at exactly FED_SKEW_QUEUE_CAP (512).
//
//   4. event_emission_during_pull and event_emission_on_reenable_with_still_held —
//      RecordsHeldForMigration fires (a) during pull()
//      when records are held, and (b) on re-enable() if held records
//      remain after replay (i.e. they are still ahead of the new version).
//
//   5. purge_interplay — when a tombstone is applied via RemoteWins, any
//      older-HLC skew-queue entries for the same (table, row_key) pair are
//      purged.

mod support;
mod hold_and_replay;
mod skew_events;
mod skew_purge;
