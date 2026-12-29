import Foundation
import LocusKit
import Testing
@testable import MootCommunityDaemon

@Test func offeredActionDrawersAreTheFirstTwentyActiveByID() {
    let instant = Date(timeIntervalSince1970: 0)
    let ids = [
        "drawer-21", "drawer-20", "drawer-19", "drawer-18", "drawer-17", "drawer-16", "drawer-15",
        "drawer-14", "drawer-13", "drawer-12", "drawer-11", "drawer-10", "drawer-09", "drawer-08",
        "drawer-07", "drawer-06", "drawer-05", "drawer-04", "drawer-03", "drawer-02", "drawer-01"
    ]
    let active = ids.map { id in
        Drawer(id: id, content: "content", parentNodeId: "node", addedBy: "user",
               filedAt: instant, eventTime: instant, embeddingModelID: "model")
    }
    let tombstoned = Drawer(id: "drawer-00", content: "content", parentNodeId: "node", addedBy: "user",
                            filedAt: instant, eventTime: instant, embeddingModelID: "model", tombstonedAt: instant)
    let system = Drawer(id: "drawer-00-system", content: "content", parentNodeId: "node", addedBy: "system:test",
                        filedAt: instant, eventTime: instant, embeddingModelID: "model")

    let offered = CommunityReviewEngine.offeredActionDrawers(active + [tombstoned, system])
    #expect(offered.map(\.id) == [
        "drawer-01", "drawer-02", "drawer-03", "drawer-04", "drawer-05", "drawer-06", "drawer-07",
        "drawer-08", "drawer-09", "drawer-10", "drawer-11", "drawer-12", "drawer-13", "drawer-14",
        "drawer-15", "drawer-16", "drawer-17", "drawer-18", "drawer-19", "drawer-20"
    ])
}
