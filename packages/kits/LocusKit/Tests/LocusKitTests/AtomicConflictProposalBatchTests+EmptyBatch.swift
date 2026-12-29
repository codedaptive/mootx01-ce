import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    @Test
    func g8_empty_batch() async throws {
        for backend in Backend.allCases {
            let f = try await Self.makeFixture(backend)
            let counter = BatchSessionCounter()
            let installed = await f.store.installSourceMutationObserver(backing: f.storage, observer: counter)
            #expect(installed, "\(backend): the counting observer installs on the fixture storage")

            let result = try await f.store.fileAtomicConflictProposals([], now: Self.filedNow)
            #expect(result == .filed([]), "\(backend): an empty batch answers filed([])")
            #expect(counter.sessions == 0, "\(backend): an empty batch opens no source transaction")
            #expect(try await Self.contradicts(f.store).isEmpty, "\(backend): an empty batch writes nothing")
        }
    }
}

/// Counts the source transactions an observer is asked to open a session for.
private final class BatchSessionCounter: DrawerSourceMutationObserver, @unchecked Sendable {
    private let lock = NSLock()
    private var made = 0

    var sessions: Int {
        lock.lock(); defer { lock.unlock() }
        return made
    }

    func makeSession() -> any DrawerSourceMutationSession {
        lock.lock(); defer { lock.unlock() }
        made += 1
        return BatchQuietSession()
    }
}

/// A session that records nothing and never fails.
private struct BatchQuietSession: DrawerSourceMutationSession {
    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {}
    func finish(rows: any RowStore, now: Date) async throws {}
}
