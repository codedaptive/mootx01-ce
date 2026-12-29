// DrainOwedSweepSupport.swift
//
// Setup for DrainOwedSweepTests: a fake of GLK's two sweep operations and the
// recorder that keeps the sweep's log lines and reindex calls in order. The
// fake throws any error a row gives it (SweepFailure, or GLK's estateNotOpen).

import Foundation
@testable import mootx01

/// The error a fake GLK call throws; its description is "sweepFailed".
enum SweepFailure: Error, Sendable { case sweepFailed }

/// One thing the sweep did, in order: a stderr line, or a reindex call with its arguments.
enum SweepEvent: Equatable, Sendable {
    case log(String)
    case reindex(handle: Int, retrainTail: Bool, among: Set<String>?, budget: Duration?)
}

/// The sweep's log lines and reindex calls, in the order they happened.
final class SweepRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [SweepEvent] = []

    func record(_ event: SweepEvent) { lock.withLock { recorded.append(event) } }

    var events: [SweepEvent] { lock.withLock { recorded } }
}

/// GLK's two sweep operations, answering with the row's results.
actor FakeOwedReindexing: DrainOwedReindexing {
    let owed: Result<Int, any Error>
    let queued: Result<Int, any Error>
    let recorder: SweepRecorder

    init(owed: Result<Int, any Error>, queued: Result<Int, any Error>, recorder: SweepRecorder) {
        self.owed = owed
        self.queued = queued
        self.recorder = recorder
    }

    func encodeUnqueuedOwed(_ handle: Int) async throws -> Int { try owed.get() }

    func reindexMissing(
        handle: Int, now: Date, retrainTail: Bool, among: Set<String>?, drainWaitBudget: Duration?
    ) async throws -> Int {
        recorder.record(.reindex(handle: handle, retrainTail: retrainTail, among: among, budget: drainWaitBudget))
        return try queued.get()
    }
}
