// Tests fail-closed decoding of provenance sensitivity raw values.
import Testing
@testable import LocusKit

@Suite struct SensitivityFailClosedTests {
    @Test(arguments: Array(Int64(0)...Int64(63)) + [-1, Int64.min, 64])
    func failClosed(raw: Int64) {
        let expected: Sensitivity
        switch raw {
        case 0: expected = .normal
        case 16: expected = .elevated
        case 32: expected = .restricted
        case 48: expected = .secret
        default: expected = .secret
        }
        #expect(Sensitivity.failClosed(raw: raw) == expected)
    }
}
