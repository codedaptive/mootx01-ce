import Foundation
import PersistenceKit

/// The authorizing observer `DerivationSyncStorage.observer` returns. A drawers or
/// derived-table stream has one worker that takes table changes, drawer source events
/// and due retries in the order they arrive, and finishes each item, a retraction
/// scan and every delete it emits included, before it takes the next. A write that
/// arrives during a scan is therefore delivered after the scan's deletes, never before
/// them: the engine stamps clocks in delivery order, so a stale delete delivered later
/// would win over the newer write on a peer.
struct DerivedObserver: StorageObserver {
    /// One item for the worker, in arrival order.
    private enum Arrival: Sendable {
        case change(TableChange)
        case source(TableChange)
        case retry(PendingRetraction)
        /// The observed table's own stream ended, so the outgoing stream ends.
        case changesEnded
    }

    let base: any StorageObserver
    let owner: DerivationSyncStorage

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        guard DerivationSyncStorage.derivedTables.contains(table) || table == "drawers" else {
            return base.observe(table: table, events: events)
        }
        let changes = base.observe(table: table, events: events)
        let sources = base.observe(table: "drawers", events: [.update, .delete])
        return AsyncStream { continuation in
            let (inbox, arrivals) = AsyncStream<Arrival>.makeStream()
            let (retryRequests, retrySchedule) = AsyncStream<PendingRetraction>.makeStream()
            let retries = RetractionRetryQueue(table: table, owner: owner,
                output: continuation, schedule: retrySchedule)
            let changesFeed = Task {
                for await change in changes { arrivals.yield(.change(change)) }
                arrivals.yield(.changesEnded)
            }
            let sourcesFeed = Task {
                for await source in sources { arrivals.yield(.source(source)) }
            }
            // Only the backoff wait runs here; the retry itself joins the worker's queue.
            let retryTimers = Task {
                await withDiscardingTaskGroup { group in
                    for await request in retryRequests {
                        group.addTask {
                            do { try await Task.sleep(until: request.deadline, clock: .continuous) }
                            catch { return }
                            arrivals.yield(.retry(request))
                        }
                    }
                }
            }
            let worker = Task {
                for await arrival in inbox {
                    switch arrival {
                    case .change(let change): await forward(change, table: table, to: continuation)
                    case .source(let source): await scan(source, retries: retries)
                    case .retry(let request): await retries.retry(request)
                    case .changesEnded: continuation.finish(); return
                    }
                }
            }
            continuation.onTermination = { _ in
                changesFeed.cancel()
                sourcesFeed.cancel()
                retryTimers.cancel()
                worker.cancel()
                retrySchedule.finish()
                arrivals.finish()
                // The sources still pending never had their retractions delivered: report them.
                Task {
                    await retries.end()
                    guard let observerDidEnd = owner.observerDidEnd else { return }
                    // A scan can suspend end()'s reporting. Joining the worker joins that scan
                    // and the abandonment report it defers; the other joins cover the feeds and timers.
                    await worker.value
                    await retryTimers.value
                    await changesFeed.value
                    await sourcesFeed.value
                    observerDidEnd()
                }
            }
        }
    }

    /// Delivers one change of the observed table: deletes body-free, permitted inserts and
    /// updates as they are, a refused update as a body-free delete; an update of local-only
    /// columns and a refused insert deliver nothing.
    private func forward(_ change: TableChange, table: String,
                         to output: AsyncStream<TableChange>.Continuation) async {
        if change.event == .delete {
            // Preserve deletion propagation without retaining old body fields.
            output.yield(TableChange(table: table, event: .delete,
                rowKey: change.rowKey, values: nil, hlc: change.hlc, origin: change.origin))
            return
        }
        guard !DerivationSyncStorage.isLocalOnlyUpdate(change) else { return }
        do {
            if let values = change.values, try await owner.permitsOutbound(table: table, values: values) {
                output.yield(change)
            } else if change.event == .update {
                output.yield(TableChange(table: table, event: .delete,
                    rowKey: change.rowKey, values: nil, origin: change.origin))
            }
        } catch {
            owner.reportFailure(.authorizerError(table: table, rowKey: change.rowKey,
                event: change.event, detail: String(describing: error)))
        }
    }

    /// Scans the retractions a local drawer change can cause; sync-applied changes scan nothing.
    private func scan(_ source: TableChange, retries: RetractionRetryQueue) async {
        guard source.origin != .syncApply, let rowKey = source.rowKey else { return }
        // Updates retain the exact source PK. Body-free deletes must
        // cover both the uppercase and lowercase UUID spellings in source-indexed rows.
        let sourceIDs: Set<String>
        if case .text(let id)? = source.values?["id"] {
            sourceIDs = [id]
        } else {
            sourceIDs = [rowKey.uuidString, rowKey.uuidString.lowercased()]
        }
        for sourceID in sourceIDs {
            // Report and retain failed scans for backoff retries; a fresh source event scans without waiting for the backoff.
            await retries.scan(sourceID: sourceID)
        }
    }

    func observeBlobs() -> AsyncStream<BlobChange> { base.observeBlobs() }
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { base.observeDirtyChain() }
}
