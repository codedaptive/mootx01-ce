import Foundation
import MootCommunityUI
import Testing

// Boundary tests for the operations workspace's section labels.

@Suite("Operations workspace — accessibility")
@MainActor
struct WorkspaceAccessibilityTests {

    @Test("each section entry has a non-empty display label")
    func sectionEntriesHaveLabels() {
        let model = CommunityOperationsWorkspaceModel(
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )
        for section in model.sections {
            #expect(!section.label.isEmpty,
                    "section '\(section.id)' must have a non-empty accessibility label")
        }
    }
}
