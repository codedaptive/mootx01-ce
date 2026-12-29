// Tests fail-closed decoding of sensitivity from provenance words.
import Testing
@testable import LocusKit

@Suite struct SensitivityFailClosedProvenanceTests {
    // The shared bits set source type 3, confirmation 2, confidence 16 and enrichment status 1.
    @Test(arguments: [
        (word: Int64(0x10_1008_0003), expected: Sensitivity.normal),
        (word: Int64(0x10_1008_0003) | (Int64(16) << 30), expected: .elevated),
        (word: Int64(0x10_1008_0003) | (Int64(32) << 30), expected: .restricted),
        (word: Int64(0x10_1008_0003) | (Int64(48) << 30), expected: .secret),
        (word: Int64(0x10_1008_0003) | (Int64(8) << 30), expected: .secret),
        (word: ((Int64(1) << 30) - 1) | (Int64(-1) << 36), expected: .normal),
        (word: Int64.min | (Int64(16) << 30), expected: .elevated),
    ])
    func failClosedFromProvenance(_ row: (word: Int64, expected: Sensitivity)) {
        #expect(Sensitivity.failClosed(provenance: row.word) == row.expected)
    }
}
