import SubstrateTypes
import Testing
@testable import LocusKit

// The declared state-raw sets every LocusKit liveness reader branches on
// (`DeclaredStateRaws`). These mirror the three Rust unit tests on
// `declared_state_raws` (rust/src/declared_state_raws/tests.rs), so the two ports
// name the same sets: Cluster A 0-3, Cluster B 16-19, the terminal raw 32
// alone, and the undeclared gap 4-15 between A and B.

@Suite("Declared state raws")
struct DeclaredStateRawsTests {

    @Test("the clusters plus the tombstone (33) are exactly the declared RowState raws; the terminal set is [32]")
    func declaredSetIsTheClustersPlusTombstone() {
        // The tombstone is added once here, as the Rust test does: it is
        // declared but sits in no cluster set, because the evaluator drops it
        // before any cluster filter runs.
        let named = (DeclaredStateRaws.currentlyBelieved + DeclaredStateRaws.knewPast
            + DeclaredStateRaws.terminal + [33]).sorted()
        let declared = RowState.allCases.map { Int64($0.rawValue) }.sorted()
        #expect(named == declared, "the named sets \(named) differ from the declared raws \(declared)")
        #expect(DeclaredStateRaws.terminal == [32], "terminal is \(DeclaredStateRaws.terminal)")
    }

    @Test("only raws 0-3 are currently believed; every other raw, declared or not, is retired")
    func onlyClusterAIsCurrentlyBelieved() {
        for raw in Int64(0)..<64 {
            #expect(DeclaredStateRaws.isCurrentlyBelieved(raw) == (raw <= 3), "raw \(raw)")
        }
    }

    @Test("the undeclared raws below Cluster B are exactly 4-15, the gap between A and B")
    func undeclaredBelowKnewPastIsTheGapBetweenAAndB() {
        #expect(DeclaredStateRaws.undeclaredBelowKnewPast == 4...15)
    }
}
