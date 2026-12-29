import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    @Test
    func g1_stale_second() async throws {
        for backend in Backend.allCases {
            let f = try await Self.makeFixture(backend)
            let p1 = try Self.request(f.a, f.b)
            let p2 = try Self.request(f.c, f.d)
            try await Self.editContent(f.storage, of: f.d, to: "d changed after analysis")
            let result = try await f.store.fileAtomicConflictProposals([p1, p2], now: Self.filedNow)
            #expect(result == .stale(index: 1), "\(backend): a stale second request answers stale(index: 1)")
            #expect(try await Self.contradicts(f.store).isEmpty,
                    "\(backend): a stale batch writes nothing, so P1 has no tunnel")
        }

        let (estate, f) = try await Self.makeEstateFixture()
        let p1 = try Self.request(f.a, f.b)
        let p2 = try Self.request(f.c, f.d)
        try await Self.editContent(f.storage, of: f.d, to: "d changed after analysis")
        #expect(try await estate.fileAtomicConflictProposals([p1, p2], now: Self.filedNow) == .stale(index: 1),
                "Estate: a stale second request answers stale(index: 1)")
        let estateStore = await estate.store
        #expect(try await Self.contradicts(estateStore).isEmpty, "Estate: a stale batch writes nothing")
    }

    @Test
    func g5_stale_first() async throws {
        for backend in Backend.allCases {
            // Control: with nothing stale, the second request's decline policy is consulted.
            let control = try await Self.makeFixture(backend)
            let controlPolicy = BatchPolicyCounter()
            _ = try await control.store.fileAtomicConflictProposals([
                try Self.request(control.a, control.b),
                try Self.request(control.c, control.d, decline: { _, _, _ in controlPolicy.consult() }),
            ], now: Self.filedNow)
            #expect(controlPolicy.count == 1, "\(backend): a fresh second request is evaluated")

            let f = try await Self.makeFixture(backend)
            let policy = BatchPolicyCounter()
            let p1 = try Self.request(f.a, f.b)
            let p2 = try Self.request(f.c, f.d, decline: { _, _, _ in policy.consult() })
            try await Self.editContent(f.storage, of: f.a, to: "a changed after analysis")
            let result = try await f.store.fileAtomicConflictProposals([p1, p2], now: Self.filedNow)
            #expect(result == .stale(index: 0), "\(backend): a stale first request answers stale(index: 0)")
            #expect(try await Self.contradicts(f.store).isEmpty, "\(backend): nothing is filed")
            #expect(policy.count == 0, "\(backend): the request after the stale one is never evaluated")
        }
    }
}

/// Counts how often a request's decline policy is consulted. The lock lets the policy's
/// `@Sendable` closure capture it.
private final class BatchPolicyCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var consulted = 0

    var count: Int {
        lock.lock(); defer { lock.unlock() }
        return consulted
    }

    /// The policy: records the call and never suppresses filing.
    func consult() -> Bool {
        lock.lock(); defer { lock.unlock() }
        consulted += 1
        return false
    }
}
