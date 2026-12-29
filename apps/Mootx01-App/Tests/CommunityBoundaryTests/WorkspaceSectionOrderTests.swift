import Foundation
import MootCommunityUI
import Testing

// Boundary tests for the operations workspace's section order and section IDs
// across model instances.

@Suite("Operations workspace — deterministic section order")
@MainActor
struct WorkspaceSectionOrderTests {

    @Test("section IDs appear in the declared stable order")
    func sectionOrderIsDeterministic() {
        let model = CommunityOperationsWorkspaceModel(
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )
        // Declared stable order: review → obsidian → transfer → lan.
        // This order is fixed by explicit stable IDs, never by locale ordering.
        let ids = model.sections.map(\.id)
        #expect(ids == [
            "workspace.review",
            "workspace.obsidian",
            "workspace.transfer",
            "workspace.lan",
        ], "section order must be stable and locale-independent")
    }

    @Test("section IDs are stable across model re-instantiation")
    func sectionIDsStableAcrossInstances() {
        let model1 = CommunityOperationsWorkspaceModel(
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )
        let model2 = CommunityOperationsWorkspaceModel(
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )
        #expect(model1.sections.map(\.id) == model2.sections.map(\.id),
                "section IDs must be stable across re-instantiation")
    }
}
