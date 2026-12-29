import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    @Test
    func g6_equatable() {
        let t = Tunnel(
            id: "tunnel-1", sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: "a",
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: "b",
            label: "pair", kind: .contradicts, addedBy: "test", filedAt: Self.base)
        let other = Tunnel(
            id: "tunnel-2", sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: "a",
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: "b",
            label: "pair", kind: .contradicts, addedBy: "test", filedAt: Self.base)

        #expect(AtomicConflictProposalOutcome.created(t) == .created(t))
        #expect(AtomicConflictProposalOutcome.created(t) != .existing(t))
        #expect(AtomicConflictProposalOutcome.stale == .stale)
        #expect(AtomicConflictProposalOutcome.settled != .stale)
        #expect(FiledConflictProposalOutcome.existing(t) == .existing(t))
        #expect(FiledConflictProposalOutcome.existing(t) != .existing(other))
        #expect(AtomicConflictProposalBatchOutcome.filed([.created(t)]) == .filed([.created(t)]))
        #expect(AtomicConflictProposalBatchOutcome.stale(index: 1) != .stale(index: 0))
        #expect(AtomicConflictProposalBatchOutcome.filed([]) != .stale(index: 0))
    }

    @Test
    func g7_one_element() async throws {
        for backend in Backend.allCases {
            for scenario in Scenario.allCases {
                let (single, singleRequest) = try await Self.prepare(scenario, backend)
                let (batch, batchRequest) = try await Self.prepare(scenario, backend)
                let singleOutcome = try await single.store.fileAtomicConflictProposal(singleRequest, now: Self.filedNow)
                let batchOutcome = try await batch.store.fileAtomicConflictProposals([batchRequest], now: Self.filedNow)

                #expect(Self.singleAnswer(singleOutcome) == scenario.expected,
                        "\(backend) \(scenario): the scenario reaches its case through the single filer")
                #expect(Self.answers(batchOutcome) == [Self.singleAnswer(singleOutcome)],
                        "\(backend) \(scenario): the one-element batch answers the single filer's case")
                let batchCount = try await Self.contradicts(batch.store).count
                let singleCount = try await Self.contradicts(single.store).count
                #expect(batchCount == singleCount, "\(backend) \(scenario): both write the same number of tunnels")
            }
        }
    }
}
