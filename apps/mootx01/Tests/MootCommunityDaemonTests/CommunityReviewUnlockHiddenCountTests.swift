import Foundation
import LocusKit
import Testing
@testable import MootCommunityDaemon

private func reviewDrawer(
    sensitivity: AdjectiveSensitivity = .normal,
    exportability: AdjectiveExportability = .private_,
    addedBy: String = "user",
    tombstonedAt: Date? = nil
) -> Drawer {
    Drawer(
        content: "record",
        parentNodeId: "study",
        addedBy: addedBy,
        filedAt: Date(timeIntervalSince1970: 0),
        embeddingModelID: "test",
        tombstonedAt: tombstonedAt,
        adjectiveBitmap: (Int64(sensitivity.rawValue) << 6) | (Int64(exportability.rawValue) << 12)
    )
}

@Suite struct CommunityReviewUnlockHiddenCountTests {
    private let unlock = CommunityReviewUnlock(maximumSensitivity: .elevated, exportableOnly: false)

    @Test func countsRestrictedAndSecretDrawers() {
        let drawers = [reviewDrawer(), reviewDrawer(sensitivity: .restricted), reviewDrawer(sensitivity: .secret)]
        #expect(unlock.hiddenCount(in: drawers) == 2)
    }

    @Test func allAdmittedDrawersHaveNoHiddenCount() {
        #expect(unlock.hiddenCount(in: [reviewDrawer(), reviewDrawer()]) == 0)
    }

    @Test func emptyDrawersHaveNoHiddenCount() {
        #expect(unlock.hiddenCount(in: []) == 0)
    }

    @Test func tombstonedRestrictedDrawerIsNotCounted() {
        let drawer = reviewDrawer(sensitivity: .restricted, tombstonedAt: Date(timeIntervalSince1970: 1))
        #expect(unlock.hiddenCount(in: [drawer]) == 0)
    }

    @Test func systemRestrictedDrawerIsNotCounted() {
        let drawer = reviewDrawer(sensitivity: .restricted, addedBy: "system:x")
        #expect(unlock.hiddenCount(in: [drawer]) == 0)
    }

    @Test func exportableOnlyCountsNonPublicDrawers() {
        let unlock = CommunityReviewUnlock(maximumSensitivity: .elevated, exportableOnly: true)
        let drawers = [reviewDrawer(exportability: .private_), reviewDrawer(exportability: .public_)]
        #expect(unlock.hiddenCount(in: drawers) == 1)
    }

    @Test func hiddenCountIsNotCapped() {
        let drawers = (0..<25).map { _ in reviewDrawer(sensitivity: .restricted) }
        #expect(unlock.hiddenCount(in: drawers) == 25)
    }
}
