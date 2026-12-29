import Testing
@testable import LocusKit

@Suite struct FactExtractorModelRowActiveFlagTests {
    private func row(_ bitmap: Int64) -> FactExtractorModelRow {
        FactExtractorModelRow(recipeID: "recipe", providerID: "provider", modelID: "model", modelVersion: "r1",
                              schemaVersion: "v1", extractorKind: "closure", maximumInputCharacters: 1000,
                              maximumFactsPerSource: 16, stateBitmap: bitmap)
    }

    @Test func activeFlagAndBooleanInitializers() {
        #expect(FactExtractorModelRow.activeFlag == 1)
        #expect(FactExtractorModelRow.activeFlag > 0)
        let defaultRow = FactExtractorModelRow(recipeID: "recipe", providerID: "provider", modelID: "model", modelVersion: "r1", schemaVersion: "v1", extractorKind: "closure", maximumInputCharacters: 1000, maximumFactsPerSource: 16)
        let inactive = FactExtractorModelRow(recipeID: "recipe", providerID: "provider", modelID: "model", modelVersion: "r1", schemaVersion: "v1", extractorKind: "closure", maximumInputCharacters: 1000, maximumFactsPerSource: 16, isActive: false)
        let active = FactExtractorModelRow(recipeID: "recipe", providerID: "provider", modelID: "model", modelVersion: "r1", schemaVersion: "v1", extractorKind: "closure", maximumInputCharacters: 1000, maximumFactsPerSource: 16, isActive: true)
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
