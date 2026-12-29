import Testing
@testable import LocusKit

@Suite struct EncoderModelRowActiveFlagTests {
    private func row(_ bitmap: Int64) -> EncoderModelRow {
        EncoderModelRow(modelID: "model", modelVersion: "r1", dim: 384, queryPrefix: "", docPrefix: "",
                        pooling: .mean, tokenizerHash: "hash", windowWords: 60, overlapDivisor: 2,
                        maxSpans: 32, maxSequence: 256, stateBitmap: bitmap)
    }

    @Test func activeFlagAndBooleanInitializers() {
        #expect(EncoderModelRow.activeFlag == 1)
        #expect(EncoderModelRow.activeFlag > 0)
        let defaultRow = EncoderModelRow(modelID: "model", modelVersion: "r1", dim: 384, queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "hash", windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 256)
        let inactive = EncoderModelRow(modelID: "model", modelVersion: "r1", dim: 384, queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "hash", windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 256, isActive: false)
        let active = EncoderModelRow(modelID: "model", modelVersion: "r1", dim: 384, queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "hash", windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 256, isActive: true)
        #expect(defaultRow.stateBitmap == 0 && !defaultRow.isActive)
        #expect(inactive.stateBitmap == 0 && !inactive.isActive)
        #expect(active.stateBitmap == 1 && active.isActive)
    }

    @Test(arguments: [(Int64(0), false), (1, true), (2, false), (3, true), (4, false), (5, true), (0x7FFF_FFFF_FFFF_FFFE, false), (0x7FFF_FFFF_FFFF_FFFF, true)])
    func bitmapControlsActive(bitmap: Int64, expected: Bool) {
        let result = row(bitmap)
        #expect(result.stateBitmap == bitmap)
        #expect(result.isActive == expected)
    }

    @Test func equalityIncludesAllBitmapBits() {
        #expect(row(3) == row(3))
        #expect(row(3) != row(1))
        #expect(row(2) != row(0))
    }
}
