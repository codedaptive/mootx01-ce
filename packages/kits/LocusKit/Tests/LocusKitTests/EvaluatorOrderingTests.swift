import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct EvaluatorOrderingTests {
    func drawer(_ id: String, _ content: String, time: TimeInterval = 1_700_000_000,
                        parent: String = "room") -> Drawer {
        Drawer(id: id, content: content, parentNodeId: parent, addedBy: "test",
               filedAt: Date(timeIntervalSince1970: 1_700_000_100),
               eventTime: Date(timeIntervalSince1970: time), embeddingModelID: "test")
    }
}
