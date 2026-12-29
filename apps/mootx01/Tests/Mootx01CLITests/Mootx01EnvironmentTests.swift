import Foundation
import Testing
@testable import mootx01

@Suite struct Mootx01EnvironmentTests {
    @Test(arguments: ["bound", "nested"])
    func currentEnvironment(_ row: String) {
        switch row {
        case "bound":
            Mootx01Environment.$override.withValue(["MOOTX01_FROZEN": "1"]) {
                #expect(Mootx01Environment.current == ["MOOTX01_FROZEN": "1"])
            }
        default:
            Mootx01Environment.$override.withValue(["MOOTX01_SUBJECT_RIDER": "0"]) {
                let inner = Mootx01Environment.current.merging(["MOOTX01_HTTP_PORT": "abc"]) { _, new in new }
                Mootx01Environment.$override.withValue(inner) {
                    #expect(Mootx01Environment.current == ["MOOTX01_SUBJECT_RIDER": "0", "MOOTX01_HTTP_PORT": "abc"])
                }
            }
        }
    }
}
