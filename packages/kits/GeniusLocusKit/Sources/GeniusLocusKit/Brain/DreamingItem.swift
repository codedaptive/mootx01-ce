// DreamingItem.swift — the dreaming-queue job payload.
//
// Each recall that surfaces ≥ 2 distinct drawers enqueues one DreamingItem
// onto the estate's shared queue.sqlite under stream_id = "dreaming". The item
// groups the co-recalled drawer set so the REM-ALPHA drainer can form
// co-recall pairs without re-reading recall_trace.
//
// Field names are the on-disk payload schema: the dreaming drainer reads the
// payload it finds on disk, so the names must not change.
//
// This payload is drained by REM-ALPHA. No drain loop or DrainLease lives here;
// the lease is the drainer's concern.

import Foundation

/// The payload carried by a `"dreaming"` stream job.
///
/// One item is enqueued per external recall that surfaces ≥ 2 distinct drawers.
/// `recallEventId` groups the co-recalled set (Decision 3): the drainer unions
/// all drawer sets from a drain window to form co-recall pairs. `drawerIds` lists
/// the surfaced drawer ids in result order (deterministic, same order as the recall
/// return value).
///
/// Codable: encoded as JSON and stored in `Job.payload`. JSON keys are snake_case
/// (`recall_event_id`, `drawer_ids`), mapped explicitly by `CodingKeys`.
public struct DreamingItem: Codable, Sendable {

    /// A fresh id generated once per recall event. Groups the co-recalled set
    /// in the drainer's union pass; not used for deduplication. Same id-shape as
    /// `JobID` (32-character lowercase hex UUID, no hyphens) per the queue convention.
    public let recallEventId: String

    /// Surfaced drawer ids from the recall result, in result order. The drainer
    /// reads these to form co-recall pairs (Decision 1). Count is always ≥ 2
    /// (the ≥ 2 guard is enforced at enqueue time by `enqueueDreamingItem`).
    public let drawerIds: [String]

    enum CodingKeys: String, CodingKey {
        case recallEventId = "recall_event_id"
        case drawerIds = "drawer_ids"
    }
}
