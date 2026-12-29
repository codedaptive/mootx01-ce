import Foundation
import Testing
@testable import LocusKit

/// AC-2 and AC-5 (SPEC_CONSOLIDATION_VAGUE_RECALL §7): consolidation transaction
/// correctness and candidate-pool shrinkage.
///
/// AC-2 (shrinkage): on a fixture estate, the post-consolidation candidate pool
/// (drawersEligibleForConsolidation) is smaller by exactly the absorbed count.
///
/// AC-5 (supersession containment): consolidateTransactionally creates
/// `_consolidated_from` tunnels (vague→constituent), sets bit-21 on each
/// constituent in the same transaction, and never touches constituent state.
/// foldIn adds a single constituent with the same invariants, subject to the
/// level-2 cap.
///
/// Also covers constituentIDsForVagueItem round-trip and the pre-condition
/// rejection paths (< 3 constituents, non-vague drawer, level cap).
@Suite("ConsolidationTransactionTests — AC-2 / AC-5", .scratchDirectory)
struct ConsolidationTransactionTests {

    // MARK: - Fixtures

    func makeTempURL() -> URL {
        let name = "locuskit-consol-\(UUID().uuidString).sqlite"
        return TestScratch.directory.appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    /// Create a plain episodic drawer (no vague bits).
    func episodicDrawer(id: String) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "episodic content \(id)",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: t(1_700_000_000),
            embeddingModelID: "test-model-v1"
        )
    }

    /// Create a vague drawer with is_vague (bit 20) set.
    func vagueDrawer(id: String) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "vague summary \(id)",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: t(1_700_001_000),
            embeddingModelID: "test-model-v1",
            operationalBitmap: DrawerFeatureFlags.isVague.rawValue
        )
    }
}
