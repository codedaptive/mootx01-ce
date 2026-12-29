import Foundation
import PersistenceKit
import SubstrateTypes

/// Separate from GLK's request actor. One detached task owns each refresh
/// until completion. Wrapping an actor-isolated rebuild in a plain Task would
/// not isolate its work.
package actor MatrixRefreshWorker {
    let storage: any Storage
    let estateID: UUID
    let store: MatrixRecordStore
    var task: Task<MatrixTier?, Error>?
    var lastResult: Result<MatrixTier?, Error>?
    private var runningFrozen = false
    private var runningTraining = false
    var statusValue = MatrixRefreshStatus()
    var closed = false
    var serial: UInt64 = 0
    /// Package-internal observation seam for the explicit rebuild's tests. Called with
    /// the `now` of each request that joins the running pass instead of starting one.
    /// Nil in production, so the coalescing path does no extra work.
    package var coalesceObserver: (@Sendable (Date) -> Void)?

    /// Installs the test observer through actor isolation.
    package func setCoalesceObserver(_ observer: (@Sendable (Date) -> Void)?) {
        coalesceObserver = observer
    }

    package init(storage: any Storage, estateID: UUID) {
        self.storage = storage; self.estateID = estateID
        self.store = MatrixRecordStore(storage: storage)
    }

    func status() async throws -> MatrixRefreshStatus {
        var value = try await store.statusMetadata(estateID: estateID)
        value.phase = statusValue.phase; value.reason = statusValue.reason
        return value
    }

    package func request(now: Date, frozen: Bool, limits: MatrixRefreshLimits, trainingOnly: Bool = false,
                 publish: @escaping @Sendable (MatrixTier) async -> Void) throws -> MatrixRefreshDisposition {
        guard !closed else { throw CancellationError() }
        if task != nil {
            guard frozen == runningFrozen, trainingOnly || !runningTraining else { throw MatrixRecordError.publicationConflict }
            coalesceObserver?(now)
            return .coalesced
        }
        runningFrozen = frozen
        runningTraining = trainingOnly
        lastResult = nil
        serial &+= 1
        let pass = serial
        let storage = self.storage, store = self.store, estateID = self.estateID
        statusValue.phase = .running; statusValue.reason = nil
        let work = Task.detached(priority: .utility) { () async throws -> MatrixTier? in
            if !frozen { try await store.attach() }
            let recordsPresent = try await storage.currentSchemaVersion(for: MatrixRecordStore.schemaDeclaration.kitID) > 0
            let expected = recordsPresent ? try await store.activeGeneration(estateID: estateID) : nil
            var tier: MatrixTier?
            do { tier = recordsPresent ? try await store.load(estateID: estateID, cellLimit: limits.cells) : nil }
            catch MatrixRecordError.corrupt { tier = nil } // disposable counts; calibration is separate
            if let tier { await publish(tier) }
            let sourceCount = try await storage.auditLog.count()

            // Admission bounds transient replay state. The refresh refuses
            // rather than exhausting the daemon's memory.
            var log = UnifiedAuditLog(), after: HLC?, auditCount = 0
            while true {
                try Task.checkCancellation()
                let page = try await storage.auditLog.iterate(after: after, rowID: nil, limit: 1024)
                if page.isEmpty { break }
                auditCount += page.count
                guard auditCount <= limits.auditEvents else { throw MatrixRecordError.workingSetLimit("audit replay exceeds configured event limit; refresh deferred") }
                log.add(contentsOf: page.flatMap { AuditBridge.bridge($0) })
                after = page.last?.hlc
                if page.count < 1024 { break }
                await Task.yield()
            }
            if trainingOnly, !TrainingThresholdGate().decide(transitionCount: TrainingThresholdGate.transitionCount(in: log)).isActive {
                return nil
            }
            var times: [UUID: Int64] = [:]
            var lastID: String?
            while true {
                try Task.checkCancellation()
                let predicate: StoragePredicate? = lastID.map { .gt(Column(table: "drawers", name: "id"), .text($0)) }
                let page = try await storage.rowStore.query(table: "drawers", where: predicate,
                    orderBy: [OrderClause(column: Column(table: "drawers", name: "id"))],
                    limit: 1024, offset: nil, columns: ["id", "eventTime", "filedAt"])
                if page.isEmpty { break }
                for row in page {
                    guard case let .text(id)? = row["id"], let uuid = UUID(uuidString: id) else { continue }
                    let date: Date?
                    if case let .timestamp(value)? = row["eventTime"] { date = value }
                    else if case let .timestamp(value)? = row["filedAt"] { date = value }
                    else { date = nil }
                    if let date { times[uuid] = EpochMillis.from(date) }
                }
                guard times.count <= limits.sourceRows else { throw MatrixRecordError.workingSetLimit("matrix event-time budget exceeded") }
                guard case let .text(id)? = page.last?["id"] else { throw MatrixRecordError.corrupt("drawer metadata has no cursor") }
                lastID = id
                if page.count < 1024 { break }
            }
            guard auditCount == sourceCount, try await storage.auditLog.count() == sourceCount else {
                throw MatrixRecordError.sourceChanged
            }
            try Task.checkCancellation()
            if tier != nil { tier!.incrementalUpdate(from: log, eventTimes: times) }
            else { tier = MatrixTier.fullRebuild(from: log, eventTimes: times) }
            let nowMs = EpochMillis.from(now)
            tier!.coOccurrenceDecayed = MatrixTier.decayedCoOccurrence(from: log, nowMs: nowMs)
            try Task.checkCancellation()
            tier!.temporalCausalityDecayed = MatrixTier.rebuildTemporal(from: log, eventTimes: times, decayNowMs: nowMs).temporalCausalityDecayed
            tier!.decayedAsOfMs = nowMs
            try Task.checkCancellation()
            if !frozen {
                // Remove abandoned staging from earlier attempts before adding
                // another generation. The serving generation is never pruned.
                try await store.prune(estateID: estateID, keeping: Set(expected.map { [$0] } ?? []))
                let generation = UUID().uuidString.lowercased()
                try await store.stage(estateID: estateID, tier: tier!, generation: generation, now: now, cellLimit: limits.cells)
                try Task.checkCancellation()
                try await store.publish(estateID: estateID, generation: generation, expected: expected, auditCount: sourceCount)
                // Serve the committed generation even if subsequent cleanup fails.
                await publish(tier!)
                try await store.prune(estateID: estateID, keeping: Set([generation] + (expected.map { [$0] } ?? [])))
            }
            try Task.checkCancellation()
            return tier!
        }
        task = work
        Task {
            let result = await work.result
            await finish(result, pass: pass, publish: publish)
        }
        return .queued
    }
}
