// IncrementalRowFixtures.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

// MARK: - Row fixtures

func itemRow(
    id: UUID = UUID(),
    adjectiveBitmap: Int64 = 0b0101,
    payload: Data = Data([0xDE, 0xAD])
) -> [String: TypedValue] {
    [
        "id": .uuid(id),
        "adjective_bitmap": .bitmap(adjectiveBitmap),
        "payload": .blob(payload),
        "tombstoned_at": .null,
    ]
}

func incrementalEventRow(topicID: UUID, seq: Int64, hlc: HLC, content: String = "evt") -> [String: TypedValue] {
    [
        "topic_id": .uuid(topicID),
        "seq": .int(seq),
        "hlc_stamp": .hlc(hlc),
        "content": .text(content),
    ]
}

func makeIncrementalAuditEvent(estateID: UUID, rowID: UUID, physicalTime: Int64) -> AuditEvent {
    AuditEvent(
        eventID: UUID(),
        estateUuid: estateID,
        rowId: rowID,
        hlc: HLC(physicalTime: physicalTime, logicalCount: 0, nodeID: 1),
        verb: "capture",
        beforeBitmaps: nil,
        afterBitmaps: (adjective: 0, operational: 0, provenance: 0),
        beforeLatticeAnchor: nil,
        afterLatticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0),
        actor: "test"
    )
}
