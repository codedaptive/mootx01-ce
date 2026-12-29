import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    @Test
    func storage_fault_rolls_back_and_throws() async throws {
        for backend in Backend.allCases {
            let f = try await Self.makeFixture(backend)
            let installed = await f.store.installSourceMutationObserver(
                backing: f.storage, observer: BatchFailingObserver())
            #expect(installed, "\(backend): the failing observer installs on the fixture storage")

            let batch = [try Self.request(f.a, f.b), try Self.request(f.c, f.d)]
            await #expect(throws: BatchInjectedFault.self) {
                _ = try await f.store.fileAtomicConflictProposals(batch, now: Self.filedNow)
            }
            #expect(try await Self.contradicts(f.store).isEmpty,
                    "\(backend): a fault after the body rolls back both tunnels")
        }
    }
}

/// The fault a failing session throws.
private struct BatchInjectedFault: Error {}

/// An observer whose session fails once the transaction body has returned, before commit.
private struct BatchFailingObserver: DrawerSourceMutationObserver {
    func makeSession() -> any DrawerSourceMutationSession { BatchFailingSession() }
}

private struct BatchFailingSession: DrawerSourceMutationSession {
    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {}
    func finish(rows: any RowStore, now: Date) async throws { throw BatchInjectedFault() }
}
