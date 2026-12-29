import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    @Test
    func g2_all_fresh() async throws {
        for backend in Backend.allCases {
            let f = try await Self.makeFixture(backend)
            let result = try await f.store.fileAtomicConflictProposals(
                [try Self.request(f.a, f.b), try Self.request(f.c, f.d)], now: Self.filedNow)
            #expect(Self.answers(result) == [.created, .created], "\(backend): both pairs file")
            let filed = Self.filedTunnels(result)
            let stored = try await Self.contradicts(f.store)
            #expect(stored.count == 2, "\(backend): exactly two proposed contradicts tunnels exist")
            #expect(Set(stored.map(\.id)) == Set(filed.map(\.id)),
                    "\(backend): the stored tunnels are the ones the batch named")
            #expect(stored.allSatisfy { $0.lifecycle == .proposed }, "\(backend): both are proposed")
            #expect(stored.contains { $0.sourceDrawerId == f.a.id && $0.targetDrawerId == f.b.id },
                    "\(backend): P1 is filed as (a, b)")
            #expect(stored.contains { $0.sourceDrawerId == f.c.id && $0.targetDrawerId == f.d.id },
                    "\(backend): P2 is filed as (c, d)")
        }
    }

    @Test
    func g3_retry_idempotent() async throws {
        for backend in Backend.allCases {
            let f = try await Self.makeFixture(backend)
            let batch = [try Self.request(f.a, f.b), try Self.request(f.c, f.d)]
            let created = try await f.store.fileAtomicConflictProposals(batch, now: Self.filedNow)
            let filed = Self.filedTunnels(created)
            try #require(filed.count == 2, "\(backend): the first batch files both pairs")
            let stored1 = try #require(try await f.store.getTunnel(id: filed[0].id))
            let stored2 = try #require(try await f.store.getTunnel(id: filed[1].id))

            let retry = try await f.store.fileAtomicConflictProposals(batch, now: Self.filedNow)
            #expect(retry == .filed([.existing(stored1), .existing(stored2)]),
                    "\(backend): a retry answers both pairs existing with their stored tunnels")
            #expect(try await Self.contradicts(f.store).count == 2, "\(backend): the retry writes nothing")
        }
    }

    @Test
    func g4_duplicate_pair() async throws {
        for backend in Backend.allCases {
            // The same selection replays the first tunnel; a different selection finds the live edge.
            for evidenceID in ["evidence-1", "evidence-2"] {
                let f = try await Self.makeFixture(backend)
                let result = try await f.store.fileAtomicConflictProposals([
                    try Self.request(f.a, f.b),
                    try Self.request(f.a, f.b, evidenceID: evidenceID),
                ], now: Self.filedNow)
                #expect(Self.answers(result) == [.created, .existing],
                        "\(backend) \(evidenceID): the duplicate answers existing")
                let filed = Self.filedTunnels(result)
                #expect(filed.count == 2 && filed[0].id == filed[1].id,
                        "\(backend) \(evidenceID): both answers name the one tunnel")
                #expect(try await Self.contradicts(f.store).count == 1,
                        "\(backend) \(evidenceID): exactly one tunnel is written")
            }

            // A stale duplicate is the batch's answer, and the create before it rolls back.
            let f = try await Self.makeFixture(backend)
            let duplicate = S241Fixture.with(
                try Self.request(f.a, f.b, evidenceID: "evidence-2"), sourceDigest: String(repeating: "0", count: 64))
            let result = try await f.store.fileAtomicConflictProposals(
                [try Self.request(f.a, f.b), duplicate], now: Self.filedNow)
            #expect(result == .stale(index: 1), "\(backend): a stale duplicate answers stale(index: 1)")
            #expect(try await Self.contradicts(f.store).isEmpty,
                    "\(backend): the earlier create rolls back with the stale duplicate")
        }
    }
}
