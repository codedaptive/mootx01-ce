// SummariesTests.swift
// The SummariesTests suite and its shared fixture. The tests are in SummariesTests+ListWings.swift,
// SummariesTests+ListRooms.swift and SummariesTests+Taxonomy.swift, one file per symbol.

import Foundation
import Testing
@testable import LocusKit

@Suite("SummariesTests", .scratchDirectory)
struct SummariesTests {

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    private func makeTempURL() -> URL {
        let name = "locuskit-summaries-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    // MARK: - Fixture

    /// Bundles the two stores that share a single SQLite file.
    struct TestFixture {
        let drawerStore: DrawerStore
        let nodeStore: NodeStore
        let url: URL
    }

    /// Creates a DrawerStore and a NodeStore over the same SQLite file.
    /// Both stores share the opened schema so node rows are visible to
    /// DrawerStore's node-tree queries (listWings / listRooms).
    func makeFixture() async throws -> TestFixture {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let drawerStore = try await DrawerStore(storage: storage, now: TestInstant.now)
        let nodeStore = NodeStore(storage: storage)
        return TestFixture(drawerStore: drawerStore, nodeStore: nodeStore, url: url)
    }

    /// Build a Drawer rooted at `parentNodeId` (a room node's UUID string).
    /// `listWings` / `listRooms` resolve via the node tree using this ID.
    func d(id: String, parentNodeId: String, filedAt: Date? = nil) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "c-\(id)",
            parentNodeId: parentNodeId,
            addedBy: "bilby",
            filedAt: filedAt ?? t(1_700_000_000),
            embeddingModelID: "minilm-v6"
        )
    }
}
