// Test helper for the P14DerivationSyncTests suite: waits on a storage's
// CloudKit outbox until a caller's check finds nothing missing. It wakes on the
// outbox's own change notifications, never on a clock, so a write that never
// arrives leaves the test waiting until the runner ends the run as hung.
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

/// Returns once `missing` answers nil for the outbox of `storage`.
///
/// The outbox is read in full (`limit: Int.max`): `readBatch`'s default cap keeps
/// the lowest HLCs, so it would cut off the newest entries. `missing` is asked again
/// after each outbox change and each element of `extra`, and its description is
/// printed each time it differs from the last one printed, so a run that hangs names
/// what it is waiting for without printing on every wake. When every wake source
/// has ended while something is still missing, the description is recorded as an
/// issue and the wait returns.
func awaitOutbox(
    _ storage: InMemoryStorage,
    wakingAlsoOn extra: AsyncStream<Void>? = nil,
    missing: ([OutboxEntry]) async throws -> String?
) async throws {
    // Subscribed before the first read, so no entry can land between the read
    // and the subscription unseen.
    let outboxChanges = storage.observer.observe(table: CKSideSchema.outboxTable,
        events: [.insert, .update, .delete])
    let (wake, wakeUp) = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
    let forwarder = Task {
        await withTaskGroup(of: Void.self) { group in
            group.addTask { for await _ in outboxChanges { wakeUp.yield() } }
            if let extra { group.addTask { for await _ in extra { wakeUp.yield() } } }
        }
        wakeUp.finish()
    }
    defer { forwarder.cancel() }
    var wakes = wake.makeAsyncIterator()
    var printed: String?
    while true {
        let entries = try await OutboxStore.readBatch(from: storage, limit: Int.max)
        guard let description = try await missing(entries) else { return }
        if description != printed {
            print("awaitOutbox: still missing \(description)")
            printed = description
        }
        guard await wakes.next() != nil else {
            Issue.record("awaitOutbox: every wake stream ended while still missing \(description)")
            return
        }
    }
}
