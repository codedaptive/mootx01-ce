import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// Shared setup for the DerivationObserverFailureTests suite: the storage and row helpers, the failure
// recorder, the access switch, the observer cursor and the polling wait. The failure views are in
// DerivationObserverFailureTestsSupport+FailureViews.swift.

extension DerivationObserverFailureTests {
    func storage() async throws -> InMemoryStorage {
        let s = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        try await s.open(schema: .init(kitID: "DerivationObserverFailures", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .text("content"), .int("adjectiveBitmap")], primaryKey: ["id"]),
            .init(name: "kg_facts", columns: [.text("id"), .text("sourceDrawerID"), .text("payload")], primaryKey: ["id"]),
        ]))
        return s
    }

    /// A drawer carrying `tier` in its adjective bitmap. Ids are lowercase by
    /// default; `uppercase` gives the spelling the uppercase test needs.
    func source(_ storage: any Storage, tier: Int64, uppercase: Bool = false) async throws -> String {
        let uuid = UUID().uuidString
        let id = uppercase ? uuid.uppercased() : uuid.lowercased()
        _ = try await storage.rowStore.insert(table: "drawers", values: ["id": .text(id),
            "content": .text("Private source body"), "adjectiveBitmap": .int(tier << 6)])
        return id
    }

    /// A kg_fact whose sourceDrawerID is `source`. Returns its row key.
    func insertFact(_ storage: any Storage, source: String) async throws -> UUID {
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "kg_facts",
            values: ["id": .text(id.uuidString.lowercased()), "sourceDrawerID": .text(source), "payload": .text("v0")])
        return id
    }

    func factPredicate(_ id: UUID) -> StoragePredicate {
        .eq(Column(table: "kg_facts", name: "id"), .text(id.uuidString.lowercased()))
    }

    /// A real change to the source drawer, written through the base store.
    func editSource(_ storage: any Storage, _ id: String) async throws {
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["content": .text("Private source body, edited")],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    /// Failures the observer reports, in report order. The reporter is synchronous
    /// and runs on the observer's task, so it is lock-protected and never awaits.
    final class ObserverFailureRecorder: @unchecked Sendable {
        private let lock = NSLock()
        private var recorded: [DerivationSyncFailure] = []

        func record(_ failure: DerivationSyncFailure) {
            lock.lock(); defer { lock.unlock() }
            recorded.append(failure)
        }

        var failures: [DerivationSyncFailure] {
            lock.lock(); defer { lock.unlock() }
            return recorded
        }
    }

    /// The access answer a test switches between: granted, denied, or thrown.
    actor SourceAccessSwitch {
        enum Mode: Sendable { case allow(Bool), fail }
        private var mode: Mode

        init(_ mode: Mode) { self.mode = mode }

        func setMode(_ mode: Mode) { self.mode = mode }

        func check() throws -> Bool {
            switch mode {
            case .allow(let granted): return granted
            case .fail: throw ObserverAccessFault.unavailable
            }
        }
    }

    private enum ObserverAccessFault: Error, CustomStringConvertible {
        case unavailable
        var description: String { "source access unavailable" }
    }

    /// Reads one observer stream. `next(within:)` races a read against a deadline.
    /// A read that loses is cancelled, so a missing change returns nil and the
    /// caller's #require fails by assertion instead of waiting forever.
    /// Cancelling a read ends the stream, as a departing consumer does; `end()`
    /// does that on purpose.
    final class ObserverEventCursor: @unchecked Sendable {
        private var iterator: AsyncStream<TableChange>.Iterator

        init(_ stream: AsyncStream<TableChange>) { iterator = stream.makeAsyncIterator() }

        private func advance() async -> TableChange? { await iterator.next() }

        /// Ends the stream by cancelling a read, and returns once that read has.
        func end() async {
            let read = Task { await self.advance() }
            read.cancel()
            _ = await read.value
        }

        func next(within duration: Duration) async -> TableChange? {
            await withTaskGroup(of: TableChange?.self, returning: TableChange?.self) { group in
                group.addTask { await self.advance() }
                group.addTask { () async -> TableChange? in
                    try? await Task.sleep(for: duration)
                    return nil
                }
                var winner: TableChange?
                if let first = await group.next() { winner = first }
                group.cancelAll()
                return winner
            }
        }
    }

    /// Polls `condition` every 5 ms for at most `duration`. True once it holds.
    func waitUntil(within duration: Duration, _ condition: () -> Bool) async -> Bool {
        let deadline = ContinuousClock.now + duration
        while !condition() {
            guard ContinuousClock.now < deadline else { return false }
            try? await Task.sleep(for: .milliseconds(5))
        }
        return true
    }
}
