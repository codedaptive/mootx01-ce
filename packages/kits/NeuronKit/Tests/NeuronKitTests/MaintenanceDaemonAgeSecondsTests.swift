import Testing
import Foundation
@testable import NeuronKit

@Test(arguments: [
    (Date(timeIntervalSince1970: 1_700_086_400.5004), Date(timeIntervalSince1970: 1_700_000_000), 86_400.5),
    (Date(timeIntervalSince1970: 1_700_086_400.5004), Date(timeIntervalSince1970: 1_700_000_000.0006), 86_400.499),
    (Date(timeIntervalSince1970: 1_700_086_400), Date(timeIntervalSince1970: 1_700_172_800), 0.0),
    (Date(timeIntervalSince1970: .infinity), Date(timeIntervalSince1970: -.infinity), 9.223372036854776e15),
])
func ageSecondsVectors(now: Date, stored: Date, expected: Double) {
    #expect(MaintenanceDaemon.ageSeconds(now: now, since: stored) == expected)
}
