import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    @Test("active corpus IDs filter in storage before applying the deterministic limit")
    func activeCorpusContentIDsAreFilteredBeforeLimit() async throws {
        let (store, url) = try await makeStore()

        func drawer(
            _ id: String,
            content: String,
            filedAt: TimeInterval,
            embeddingModelID: String = "minilm-v6",
            tombstonedAt: Date? = nil,
            operationalBitmap: Int64 = 0
        ) -> Drawer {
            Drawer(
                id: TestStorage.tid(id),
                content: content,
                parentNodeId: "test-parent",
                addedBy: "bilby",
                filedAt: t(filedAt),
                embeddingModelID: embeddingModelID,
                tombstonedAt: tombstonedAt,
                operationalBitmap: operationalBitmap
            )
        }

        let datasetKind = Int64(ContentKind.dataset.rawValue) << 6
        let rows = [
            drawer("empty", content: "placeholder", filedAt: 1),
            drawer("dataset", content: "dataset", filedAt: 2, operationalBitmap: datasetKind),
            drawer("tombstoned", content: "removed", filedAt: 3, tombstonedAt: t(4)),
            drawer("beta", content: "beta", filedAt: 10),
            drawer("alpha", content: "alpha", filedAt: 10),
            drawer("gamma", content: "gamma", filedAt: 10),
        ]
        for row in rows { try await store.addDrawer(row, now: TestInstant.now) }
        _ = try await store.storage.rowStore.update(
            table: "drawers",
            values: ["content": .text("")],
            where: .eq(Column(table: "drawers", name: "id"), .text(TestStorage.tid("empty"))))

        let ids = try await store.activeCorpusContentIDs(limit: 2)
        #expect(ids == [TestStorage.tid("alpha"), TestStorage.tid("beta")])
    }

    /// The training-corpus ID read orders by filedAt, not eventTime. The
    /// fixture files the rows in the order early, middle, late while their
    /// event times run middle, late, early, so an eventTime sort would return
    /// middle, late, early.
    @Test("active corpus IDs follow filedAt order, not eventTime order")
    func activeCorpusContentIDsFollowFiledAtNotEventTime() async throws {
        let (store, url) = try await makeStore()

        func drawer(_ id: String, content: String, filedAt: TimeInterval, eventTime: TimeInterval) -> Drawer {
            Drawer(
                id: TestStorage.tid(id),
                content: content,
                parentNodeId: "test-parent",
                addedBy: "bilby",
                filedAt: t(filedAt),
                eventTime: t(eventTime),
                embeddingModelID: "minilm-v6"
            )
        }

        let rows = [
            drawer("late", content: "xray", filedAt: 30, eventTime: 200),
            drawer("early", content: "zulu", filedAt: 10, eventTime: 300),
            drawer("middle", content: "yankee", filedAt: 20, eventTime: 100),
        ]
        for row in rows { try await store.addDrawer(row, now: TestInstant.now) }

        let ids = try await store.activeCorpusContentIDs(limit: 3)
        #expect(ids == [TestStorage.tid("early"), TestStorage.tid("middle"), TestStorage.tid("late")])
    }
}
