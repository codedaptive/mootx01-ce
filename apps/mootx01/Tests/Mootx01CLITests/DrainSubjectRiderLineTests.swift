import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Drain subject rider line")
struct DrainSubjectRiderLineTests {
    @Test(arguments: [
        ("estate not open",
         GeniusLocusKitError.estateNotOpen(estateUUID: UUID(uuidString: "00000000-0000-0000-0000-00000000002A")!),
         "mootx01 drain: ✗ subject rider failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit — run `mootx01 drain` to retry",
         true),
        ("other GLK error", GeniusLocusKitError.counterExhausted,
         "mootx01 drain: subject rider unavailable — continuing without it (HLC counter exhausted: the clock cannot mint a later stamp)",
         false),
    ] as [(String, GeniusLocusKitError, String, Bool)])
    func closedEstateStopsOtherErrorsContinue(name: String, error: GeniusLocusKitError, text: String, estateClosed: Bool) {
        let outcome = DrainSubjectRiderLine.line(error: error)
        #expect(outcome.text == text, "\(name)")
        #expect(outcome.estateClosed == estateClosed, "\(name)")
    }
}
