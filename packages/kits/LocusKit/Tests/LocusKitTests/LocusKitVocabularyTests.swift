import Testing
import SubstrateTypes
import SubstrateLib
@testable import LocusKit

/// LocusKit's declared vocabulary must freeze without overlap or basis
/// collision — the precondition for arming the write gate at open.
@Suite("LocusKitVocabularyTests", .scratchDirectory)
struct LocusKitVocabularyTests {
    @Test
    func testVocabularyFreezesClean() {
        guard case .success = LocusKitVocabulary.frozen() else {
            Issue.record("LocusKit union must freeze without overlap/collision")
            return
        }
    }

    /// Every operational/provenance slot is the consumer union, disjoint
    /// from the substrate basis (which is adjective-only).
    @Test
    func testUnionIsAdjectiveDisjoint() {
        for slot in LocusKitVocabulary.unionSlots {
            #expect(slot.column != .adjective,
                "LocusKit union must not claim adjective bits (those are basis)")
        }
    }
}
