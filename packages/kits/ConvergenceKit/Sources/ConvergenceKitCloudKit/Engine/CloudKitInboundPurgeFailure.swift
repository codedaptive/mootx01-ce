// CloudKitInboundPurgeFailure.swift
//
// The error `purgeSupersededOutboxEntries` throws when an inbound apply's
// required outbox purge fails, so pull and skew replay can tell it apart.

/// A required purge failure is not an applying-write refusal, even when its
/// underlying storage error is a constraint refusal. Pull must keep its cursor
/// uncommitted, and skew replay must retain the held record.
struct CloudKitInboundPurgeFailure: Error {
    let underlyingError: any Error
}
