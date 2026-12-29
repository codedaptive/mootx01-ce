// ExpungeFenceChecks.swift: the readers, waits and assertions `CloudKitExpungeFenceTests` uses.

import Testing
import Foundation
import CloudKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

/// The title of the `items` row `id`, or nil when there is no row. The id is tried as text, which a
/// pulled row stores, and then as a UUID.
func rowTitle(_ storage: any Storage, id: UUID) async throws -> String? {
    let byText = try await storage.rowStore.query(
        table: "items", where: .eq(Column(table: "items", name: "id"), .text(id.uuidString)))
    let row: StorageRow?
    if let first = byText.first {
        row = first
    } else {
        row = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id))).first
    }
    guard case .text(let title) = row?["title"] ?? .null else { return nil }
    return title
}

/// The row keys fenced for `table`.
func fencedKeys(_ storage: any Storage, table: String = "items") async throws -> Set<UUID> {
    let rows = try await storage.rowStore.query(table: fenceTable, where: nil)
    return Set(rows.compactMap { row -> UUID? in
        guard case .text(let name) = row["table_name"], name == table,
              case .text(let key) = row["row_key"] else { return nil }
        return UUID(uuidString: key)
    })
}

/// The row keys of every queued outbox entry, parked entries excluded.
func queuedKeys(_ storage: any Storage) async throws -> Set<UUID> {
    Set(try await OutboxStore.readBatch(from: storage, limit: 100_000).compactMap { UUID(uuidString: $0.rowKey) })
}

/// The number of rows in side table `table` whose `primary_key` is `key`.
func sideRowCount(_ storage: any Storage, table: String, key: UUID) async throws -> Int {
    let rows = try await storage.rowStore.query(table: table, where: nil)
    return rows.filter { row in
        switch row["primary_key"] {
        case .text(let text)?: return UUID(uuidString: text) == key
        case .uuid(let id)?: return id == key
        default: return false
        }
    }.count
}

/// The record names the fake cloud holds in the fixture zone.
func recordNames(_ cloud: CloudZoneFake) async -> Set<String> {
    Set(await cloud.dataRecords(in: TwoEstateFixture.zoneID).map { $0.recordID.recordName })
}

/// The record types the fake cloud holds in the fixture zone.
func recordTypes(_ cloud: CloudZoneFake) async -> [String] {
    await cloud.dataRecords(in: TwoEstateFixture.zoneID).map(\.recordType)
}

/// Returns once `count` observer transactions that read the fence have committed.
/// Callers must have written `count` observed rows.
func settle(_ probe: ExpungeFenceProbe, afterFenceReads count: Int) async throws {
    var seen = 0
    for await _ in probe.state.fenceReads {
        seen += 1
        if seen == count { break }
    }
    try await probe.base.transaction(isolation: .serializable) { _ in }
}

/// Whether `error` is a transport failure.
func isTransportFailure(_ error: SyncError) -> Bool {
    if case .transportFailure = error { return true }
    return false
}

/// The node ID of a wire HLC, or -1 when it does not decode.
func remintNodeID(ofWireBytes wire: Data) -> Int {
    Int((try? HLC(wireBytes: [UInt8](wire)))?.nodeID ?? -1)
}

/// Assert actual row-store provenance, not just the ordering of racing tasks.
func expectAppendTransaction(
    _ observations: [ExpungeFenceProbeState.Observation], metadataTables: Set<String> = []
) throws {
    let appendIndex = try #require(observations.firstIndex {
        $0.call.table == outboxTable && [.insert, .insertSync].contains($0.call.op)
    })
    let transactionID = try #require(observations[appendIndex].transactionID)
    let reads = observations.enumerated().filter {
        $0.element.call.table == fenceTable && [.query, .count].contains($0.element.call.op)
    }
    try #require(!reads.isEmpty)
    for read in reads {
        #expect(read.element.transactionID == transactionID, "the fence and append must use the same transaction")
        if case .serializable? = read.element.isolation {} else { Issue.record("fence read must be serializable") }
        #expect(read.offset < appendIndex)
    }
    if case .serializable? = observations[appendIndex].isolation {} else { Issue.record("append must be serializable") }
    for table in metadataTables {
        let writes = observations.enumerated().filter {
            $0.element.call.table == table && ![.query, .count].contains($0.element.call.op)
        }
        try #require(!writes.isEmpty, "the unfenced observer must write \(table)")
        for write in writes {
            #expect(write.element.transactionID == transactionID)
            #expect(reads[0].offset < write.offset, "the fence precedes row and column HLC writes")
        }
    }
}
