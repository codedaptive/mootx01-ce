import Foundation
import PersistenceKit
import os

/// One stream's failed scans and their backoff schedule. The stream's worker
/// (`DerivedObserver`) is the only caller of `scan` and `retry`, one at a time; a
/// retry falls due on `schedule` and runs when the worker reaches it. When the stream
/// ends, each source still pending is reported abandoned once, after the scan in flight
/// settles, so a source whose scan succeeds is never reported.
actor RetractionRetryQueue {
    /// Whether the stream is still observed; once ended, no scan starts or queues a retry.
    private enum Phase { case observing, ended }
    let table: String
    let owner: DerivationSyncStorage
    let output: AsyncStream<TableChange>.Continuation
    let schedule: AsyncStream<PendingRetraction>.Continuation
    private var pending: [String: PendingRetraction] = [:]
    private var scanning = false
    private var phase = Phase.observing

    init(table: String, owner: DerivationSyncStorage,
         output: AsyncStream<TableChange>.Continuation,
         schedule: AsyncStream<PendingRetraction>.Continuation) {
        self.table = table
        self.owner = owner
        self.output = output
        self.schedule = schedule
    }

    /// Scans `sourceID` now. A failure is reported and queued for a backoff retry; a
    /// success takes the source out of pending. A scan cut short by the stream ending
    /// changes nothing, so a pending source stays pending.
    func scan(sourceID: String) async {
        guard phase == .observing, !Task.isCancelled else { return }
        scanning = true
        let previous = pending[sourceID]
        do {
            if try await retract(sourceID) { pending.removeValue(forKey: sourceID) }
        } catch where phase == .observing && !Task.isCancelled {
            let retry = PendingRetraction(sourceID: sourceID, attempt: (previous?.attempt ?? 0) + 1,
                delay: previous.map { min($0.delay * 2, .milliseconds(5000)) } ?? .milliseconds(50))
            pending[sourceID] = retry
            owner.reportFailure(.retractionLookupFailed(table: table, sourceID: sourceID,
                attempt: retry.attempt, detail: String(describing: error)))
            schedule.yield(retry)
        } catch {}
        scanning = false
        if phase == .ended { reportAbandoned() }
    }

    /// Runs the retry `request` stands for, unless a later failure or a success superseded it.
    func retry(_ request: PendingRetraction) async {
        guard pending[request.sourceID] === request else { return }
        await scan(sourceID: request.sourceID)
    }

    /// Called once the stream has terminated. Reports the pending sources now, or when the
    /// scan in flight settles.
    func end() {
        phase = .ended
        reportAbandoned()
    }

    /// One scan of `sourceID`. True when it read every page and the stream accepted every
    /// retraction it emitted; false when the stream had already ended and refused one.
    private func retract(_ sourceID: String) async throws -> Bool {
        let refused = OSAllocatedUnfairLock(initialState: false)
        try await owner.retractions(table: table, sourceID: sourceID) { [output] change in
            if case .terminated = output.yield(change) { refused.withLock { $0 = true } }
        }
        return !refused.withLock { $0 }
    }

    /// With no scan in flight, reports each pending source once as abandoned, in source-id
    /// order, and empties pending; while a scan is in flight it waits for that scan's end.
    private func reportAbandoned() {
        guard !scanning else { return }
        for (sourceID, retry) in pending.sorted(by: { $0.key < $1.key }) {
            owner.reportFailure(.retractionAbandoned(table: table, sourceID: sourceID, attempts: retry.attempt))
        }
        pending.removeAll()
    }
}
