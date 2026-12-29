import Testing
@testable import GeniusLocusKit

@Suite("ContradictionScoutSignal")
struct ContradictionScoutSignalTests {

    @Test
    func contradictionScoutLookbackIsOneCadence() {
        #expect(ContradictionScoutSignal.huntLookbackSeconds == 86_400)
    }
}
