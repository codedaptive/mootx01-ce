// VerbsClockRefusalTests.swift
//
// An exhausted audit clock refuses every write without changing the substrate.

import Foundation
import Testing
@testable import SubstrateLib
import SubstrateTypes

@Suite("Substrate verbs refuse an exhausted audit clock")
struct VerbsClockRefusalTests {
    private let top = HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1)
    private let anchor = LatticeAnchor(udcCode: 42, qidPointer: 7)

    private func freshSubstrate() -> Substrate {
        Substrate(estateUuid: UUID(uuidString: "01234567-89AB-CDEF-FEDC-BA9876543210")!,
                  hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
    }

    private func capture(_ s: inout Substrate, nounType: NounType = .drawer,
                         adjective: Int64 = 0) -> Result<UUID, SubstrateError> {
        s.capture(nounType: nounType, adjectiveBitmap: adjective,
                  operationalBitmap: 7, provenanceBitmap: 9, latticeAnchor: anchor,
                  fingerprint: .zero,
                  lineageId: UUID(uuidString: "AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE")!,
                  content: Data("preserve me".utf8), actor: "test")
    }

    private func assertExhausted<T>(_ result: Result<T, SubstrateError>) {
        guard case .failure(.counterExhausted(.counterExhausted)) = result else {
            Issue.record("expected counterExhausted, got \(result)")
            return
        }
    }

    @Test func captureRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(capture(&s))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func captureAfterRefusalGetsSequenceZeroId() throws {
        var s = freshSubstrate()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(capture(&s))
        #expect(SubstrateSnapshot(s) == before)
        s.hlc = HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)
        let id = try capture(&s).get()
        #expect(id == UUID(uuidString: "01234567-89AB-CDEF-0000-000000000000")!)
    }

    @Test func learnRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.learn(adjectiveBitmap: 0, operationalBitmap: 7,
                                provenanceBitmap: 9, latticeAnchor: anchor, fingerprint: .zero))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func proposeRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.propose(adjectiveBitmap: 1, operationalBitmap: 7,
                                  provenanceBitmap: 9, latticeAnchor: anchor, fingerprint: .zero))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func associateRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        let first = try capture(&s).get()
        let second = try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.associate(rowA: first, rowB: second, signalSourcesBitset: 1,
                                    weight: 0.5, adjectiveBitmap: 0, operationalBitmap: 7,
                                    provenanceBitmap: 9, latticeAnchor: anchor, fingerprint: .zero))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func reanchorRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        let id = try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.reanchor(rowId: id, newLatticeAnchor: LatticeAnchor(udcCode: 99, qidPointer: 3)))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func mutateRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        let id = try capture(&s, nounType: .proposal, adjective: 1 | (3 << 18)).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.mutate(rowId: id, mutationKind: .confirm,
                                 newAdjectiveBitmap: 3 | (3 << 18),
                                 newOperationalBitmap: 5, newProvenanceBitmap: 6))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func withdrawRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        let id = try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.withdraw(rowId: id))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func expungeRefusedAtTopClockLeavesSubstrateUnchanged() throws {
        var s = freshSubstrate()
        let id = try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        assertExhausted(s.expunge(rowId: id, reason: "test"))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func preconditionErrorWinsOverClockRefusal() throws {
        var s = freshSubstrate()
        try capture(&s).get()
        s.hlc = top
        let before = SubstrateSnapshot(s)
        let missingID = UUID(uuidString: "00000000-0000-0000-0000-000000000099")!
        let captureResult = s.capture(nounType: .drawer, adjectiveBitmap: 0,
                                      operationalBitmap: 0, provenanceBitmap: 0,
                                      latticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0),
                                      fingerprint: .zero)
        #expect(captureResult == .failure(.missingLatticeAnchor))
        guard case .failure(let error) = s.reanchor(rowId: missingID, newLatticeAnchor: anchor) else {
            Issue.record("expected rowNotFound")
            return
        }
        #expect(error == .rowNotFound(missingID))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func lastStampBelowTopIsUsedThenRefused() throws {
        var s = freshSubstrate()
        s.hlc = HLC(physicalTime: Int64.max, logicalCount: Int32.max - 1, nodeID: 1)
        try capture(&s).get()
        #expect(try #require(s.auditEvents.last).hlc == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1))
        let before = SubstrateSnapshot(s)
        assertExhausted(capture(&s))
        #expect(SubstrateSnapshot(s) == before)
    }

    @Test func stampCarriesAtCounterMax() throws {
        var s = freshSubstrate()
        s.hlc = HLC(physicalTime: 5, logicalCount: Int32.max, nodeID: 1)
        try capture(&s).get()
        #expect(try #require(s.auditEvents.last).hlc == HLC(physicalTime: 6, logicalCount: 0, nodeID: 1))
        #expect(s.hlc == HLC(physicalTime: 6, logicalCount: 0, nodeID: 1))
    }
}
