import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Closed estate line")
struct ClosedEstateLineTests {
    @Test(arguments: [
        ("estate not open",
         GeniusLocusKitError.estateNotOpen(estateUUID: UUID(uuidString: "00000000-0000-0000-0000-00000000002A")!),
         "mootx01 drain: ✗ basis retrain failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit — run `mootx01 drain` to retry"),
        ("other GLK error", GeniusLocusKitError.counterExhausted, nil),
    ] as [(String, GeniusLocusKitError, String?)])
    func closedLineOnlyForEstateNotOpen(name: String, error: GeniusLocusKitError, expected: String?) {
        #expect(ClosedEstateLine.line(command: "drain", step: "basis retrain", error: error) == expected, "\(name)")
    }
}
