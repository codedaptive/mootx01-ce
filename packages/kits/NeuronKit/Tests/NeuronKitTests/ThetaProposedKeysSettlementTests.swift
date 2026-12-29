import Testing
@testable import NeuronKit

@Suite struct ThetaProposedKeysSettlementTests {
    @Test func sharedKeysAreRemoved() {
        #expect(ThetaProposedKeysSettlement.remainingKeys(
            proposed: ["a|b", "c|d"], activeTunnelKeys: ["a|b", "e|f"]) == ["c|d"])
    }

    @Test func disjointKeysAreUnchanged() {
        #expect(ThetaProposedKeysSettlement.remainingKeys(
            proposed: ["a|b", "c|d"], activeTunnelKeys: ["e|f"]) == ["a|b", "c|d"])
    }

    @Test func emptySets() {
        #expect(ThetaProposedKeysSettlement.remainingKeys(proposed: [], activeTunnelKeys: []) == [])
        #expect(ThetaProposedKeysSettlement.remainingKeys(proposed: ["a|b"], activeTunnelKeys: []) == ["a|b"])
        #expect(ThetaProposedKeysSettlement.remainingKeys(proposed: [], activeTunnelKeys: ["a|b"]) == [])
    }

    @Test func remainingKeysAreProposedAndNotActive() {
        let cases: [(Set<String>, Set<String>)] = [
            ([], []), (["a"], ["a"]), (["a", "b"], ["b", "c"]),
            (["a", "c"], ["b"]), (["a", "b", "c"], ["a", "b", "c"])
        ]
        for (proposed, active) in cases {
            let remaining = ThetaProposedKeysSettlement.remainingKeys(proposed: proposed, activeTunnelKeys: active)
            #expect(remaining.isSubset(of: proposed))
            #expect(remaining.isDisjoint(with: active))
        }
    }
}
