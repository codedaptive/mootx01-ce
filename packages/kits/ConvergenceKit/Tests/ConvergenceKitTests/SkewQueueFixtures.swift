// Shared test setup for the PendingSkewQueue and SkewReplay tests: a SyncRecord builder and the first injected `now`.
import Foundation
@testable import ConvergenceKit
import SubstrateTypes

func makeSyncRecord(schemaVersion: Int = 1, table: String = "items") -> SyncRecord {
    SyncRecord(
        table: table,
        event: .update,
        rowKey: UUID(),
        values: SyncValueMap(["name": .text("hello")]),
        hlc: PackedHLC(HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)),
        schemaVersion: schemaVersion,
        kitID: "TestKit"
    )
}

/// 2026-01-01T00:00:00Z: the injected `now` for the first hold.
let skewNowFirst = Date(timeIntervalSince1970: 1_767_225_600)
