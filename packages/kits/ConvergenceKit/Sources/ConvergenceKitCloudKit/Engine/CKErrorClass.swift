// CKErrorClass.swift
//
// Classifies CKError codes into four transport-response postures for the
// per-record push result handler (PushResults.swift).
//
// WHY ONE CLASSIFICATION TABLE:
// Per-record errors from modifyRecords(atomically: false) need to be mapped
// to actions (confirm, retry, park, reclaim) in a single, auditable place.
// Spreading the logic across PushCycle or PushResults would make it hard to
// verify completeness and to update when CloudKit adds new error codes.
//
// CLASSIFICATION POSTURES:
//   retryableBackoff — transient error; honour retryAfterSeconds if present
//   reclaim          — zone or token invalid; re-establish before retrying
//   conflict         — serverRecordChanged; pull resolves via LWW before retry
//   permanent        — quota, size, or configuration error; park entry, stop retrying

import CloudKit
import Foundation

// MARK: - CKErrorClass

/// The four transport-response postures for a per-record CKError.
///
/// Used by PushResults.process to decide what to do with each failed entry:
///   .retryableBackoff → increment retry_count, leave in outbox
///   .reclaim          → increment retry_count, PushCycle logs the reclaim kind
///   .conflict         → increment retry_count, pull cycle resolves via LWW
///   .permanent        → set is_parked = 1, exclude from future push batches
public enum CKErrorClass: Equatable {
    /// Rate-limit or transient network error. Back off before retrying.
    /// `retryAfter` is the server-suggested minimum delay from
    /// `CKError.retryAfterSeconds`; nil means use the exponential backoff schedule.
    case retryableBackoff(retryAfter: TimeInterval?)

    /// Zone or change token invalid. The entry needs a reclaim before it can be
    /// re-pushed. PushCycle logs the kind; the push path does not execute the reclaim.
    case reclaim(ReclaimKind)

    /// The server holds a newer version of this record (CKError.serverRecordChanged).
    /// The entry stays in the outbox with an incremented retry_count. The next
    /// pull applies the winning server version under LWW; the outbox entry then
    /// either becomes stale (server won) or stays live for the next push (local won).
    case conflict

    /// Unrecoverable per-record failure. No amount of retrying will push this
    /// entry in its current form. Park it (is_parked = 1) and exclude from
    /// future push batches; surface via OutboxStore.parkedEntries for diagnostics.
    case permanent(PermanentReason)
}
