// ConformanceRowFixtures.swift

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport

// MARK: - Test fixtures

/// Build a live item row dict (not tombstoned).
func liveItemRow(
    id: UUID = UUID(),
    adjectiveBitmap: Int64 = 0b0101,
    payload: Data = Data([0xDE, 0xAD, 0xBE, 0xEF]),
    metadata: Data = Data(#"{"key":"value"}"#.utf8),
    capturedAt: Date = Date(timeIntervalSince1970: 1_717_200_000)  // 2024-06-01 fixed for test stability
) -> [String: TypedValue] {
    [
        "id": .uuid(id),
        "adjective_bitmap": .bitmap(adjectiveBitmap),
        "payload": .blob(payload),
        "metadata": .json(metadata),
        "captured_at": .timestamp(capturedAt),
        "tombstoned_at": .null,
    ]
}

/// Build a tombstoned item row dict.
func tombstonedItemRow(
    id: UUID = UUID(),
    adjectiveBitmap: Int64 = 0b1001,
    tombstonedAt: Date = Date(timeIntervalSince1970: 1_717_300_000)
) -> [String: TypedValue] {
    var row = liveItemRow(id: id, adjectiveBitmap: adjectiveBitmap)
    row["tombstoned_at"] = .timestamp(tombstonedAt)
    return row
}

/// Build an event row dict with a composite PK.
func conformanceEventRow(
    topicID: UUID,
    seq: Int64,
    hlc: HLC,
    content: String = "test event content"
) -> [String: TypedValue] {
    [
        "topic_id": .uuid(topicID),
        "seq": .int(seq),
        "hlc_stamp": .hlc(hlc),
        "content": .text(content),
    ]
}

/// Build a synthetic AuditEvent for audit-log replication tests.
func makeConformanceAuditEvent(
    rowId: UUID = UUID(),
    estateID: UUID = UUID(),
    physicalTime: Int64 = 1_717_200_000_000
) -> AuditEvent {
    AuditEvent(
        eventID: UUID(),
        estateUuid: estateID,
        rowId: rowId,
        hlc: HLC(physicalTime: physicalTime, logicalCount: 0, nodeID: 1),
        verb: "capture",
        beforeBitmaps: nil,
        afterBitmaps: (adjective: 0b0101, operational: 0, provenance: 0),
        beforeLatticeAnchor: nil,
        afterLatticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0),
        actor: "test"
    )
}
