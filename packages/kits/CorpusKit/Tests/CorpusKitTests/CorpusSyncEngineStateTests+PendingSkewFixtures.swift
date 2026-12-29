// Past 150 lines: the pending-skew setup for CorpusSyncEngineStateTests's tests; one file keeps the helpers its tests share.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    // MARK: - Pending-skew retirement with an erasure

    /// The source of the batch-boundary case: 450 chunks, one per covered key.
    static let boundarySource = "source-boundary"

    /// The physical times of the held pending-skew entries, in milliseconds. The erasure is
    /// stamped at `tExpunge` (the local expunge's stamp and the sender's), so `older` falls before
    /// it and `later` and `latest` fall after it.
    enum PendingSkewClock {
        static let erasure = EpochMillis.from(tExpunge)
        static let older = erasure - 50_000
        static let later = erasure + 150_000
        static let latest = erasure + 500_000
    }

    /// How the erasure of `sourceS` reaches the estate.
    enum PendingSkewPath: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// The receiver's own expunge.
        case localExpunge
        /// The sender's erasure row through a direct insert.
        case receiveInsert
        /// The sender's erasure row through a direct upsert.
        case receiveUpsert
        /// The sender's erasure row inside the caller's own transaction.
        case receiveCallerTransaction

        var testDescription: String { rawValue }
    }

    /// The engine state the estate is in when the erasure lands. A never-initialized estate
    /// has no side schema, no fence, no outbox and no pending table.
    enum PendingSkewState: String, Sendable, CaseIterable, CustomTestStringConvertible {
        case federationEnabled
        case federationDisabled
        case cloudKitEnabled
        case cloudKitDisabled
        case neverInitialized

        var testDescription: String { rawValue }

        /// The kind the normal public enable initializes, or nil when no enable runs.
        var kind: CorpusSyncEngineKind? {
            switch self {
            case .federationEnabled, .federationDisabled: return CorpusSyncEngineKind.federation
            case .cloudKitEnabled, .cloudKitDisabled: return CorpusSyncEngineKind.cloudKit
            case .neverInitialized: return nil
            }
        }

        /// Whether the public disable follows the public enable.
        var disablesAfterEnable: Bool {
            switch self {
            case .federationDisabled, .cloudKitDisabled: return true
            case .federationEnabled, .cloudKitEnabled, .neverInitialized: return false
            }
        }

        /// The initialized engine's own pending-skew table, or nil when it has none.
        var pendingTable: String? {
            switch kind {
            case .federation?: return FederationSyncEngine.pendingSkewTable
            case .cloudKit?: return CKSideSchema.pendingSkewTable
            case nil: return nil
            }
        }
    }

    /// A rollback case: a pending-skew delete fault inside the erasure's transaction, or an
    /// explicit caller abort after an otherwise valid receive.
    enum PendingSkewRollback: String, Sendable, CaseIterable, CustomTestStringConvertible {
        case localExpungeFault
        case receiveUpsertFault
        case receiveCallerTransactionFault
        case receiveCallerAbort

        var testDescription: String { rawValue }

        /// The path the erasure takes for a fault case.
        var path: PendingSkewPath {
            switch self {
            case .localExpungeFault: return .localExpunge
            case .receiveUpsertFault: return .receiveUpsert
            case .receiveCallerTransactionFault, .receiveCallerAbort: return .receiveCallerTransaction
            }
        }
    }

    /// The caller's own failure at the end of a block whose writes must roll back.
    struct PendingSkewAbort: Error {}

    /// The engine a normal public enable of `state` is given, or nil when no enable runs.
    func makeEngine(_ state: PendingSkewState) -> (any SyncEngine)? {
        switch state.kind {
        case .federation?: return FederationSyncEngine()
        case .cloudKit?: return CloudKitSchemaAdapter()
        case nil: return nil
        }
    }

    /// The normal public enable of `state`'s engine on `storage`, then the public disable when the
    /// state calls for one. A never-initialized state runs nothing.
    func initializeEngine(_ state: PendingSkewState, on storage: any Storage) async throws {
        guard let kind = state.kind, let engine = makeEngine(state) else { return }
        try await CorpusKitSync.enable(
            engine: engine, kind: kind,
            manifest: CorpusKitSync.manifest(zoneIdentifier: "pending-skew"), storage: storage)
        if state.disablesAfterEnable { try await engine.disable() }
    }

    /// A held pending-skew record for `table` and `rowKey` at physical time `millis`.
    func heldRecord(table: String, rowKey: UUID, millis: Int64, schemaVersion: Int) -> SyncRecord {
        SyncRecord(
            table: table, event: .insert, rowKey: rowKey,
            values: SyncValueMap(["id": .uuid(rowKey)]),
            hlc: PackedHLC(HLC(physicalTime: millis, logicalCount: 0, nodeID: 1)),
            schemaVersion: schemaVersion, kitID: "CorpusKit")
    }

    /// The entries of `sideTable` for `table` whose row key is one of `rowKeys`, in either spelling.
    func heldEntries(
        _ rows: any RowStore, sideTable: String, table: String, rowKeys: Set<UUID>
    ) async throws -> [StorageRow] {
        let wanted = Set(rowKeys.map { $0.uuidString.lowercased() })
        let held = try await rows.query(table: sideTable, where: nil, orderBy: [], limit: nil, offset: nil)
        return held.filter { row in
            guard case let .text(name)? = row["table_name"], name == table,
                  case let .text(key)? = row["row_key"] else { return false }
            return wanted.contains(key.lowercased())
        }
    }

    /// A typed UUID or text accepted by Foundation's `UUID(uuidString:)`, otherwise nil.
    func pendingUUID(_ value: TypedValue?) -> UUID? {
        switch value {
        case .uuid(let id)?: return id
        case .text(let text)?: return UUID(uuidString: text)
        default: return nil
        }
    }

    /// The text of each chunk row of `source`, keyed by chunk id.
    func chunkTexts(_ storage: any Storage, source: String) async throws -> [UUID: String] {
        var texts: [UUID: String] = [:]
        for row in try await guardChunkRows(storage, source: source) {
            guard let id = pendingUUID(row["id"]), case let .text(text)? = row["text"] else { continue }
            texts[id] = text
        }
        return texts
    }

    /// The erasure row a sender holds after it expunges `sourceS` at `tExpunge`, as it is sent.
    func senderErasureRow() async throws -> [String: TypedValue] {
        let sender = try await makeDevice("pending-sender")
        try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
        try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
        let rows = try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName)
        return try #require(rows.first?.values)
    }

    /// A test-only update of one owner-enqueued entry's `row_key` letter case, the spelling a Rust
    /// port writes. The update touches no other column, the entry id included.
    func relabelRowKey(
        of record: SyncRecord, to spelling: String, sideTable: String, on storage: any Storage
    ) async throws {
        let before = try await tableSnapshot(storage, table: sideTable)
        let changed = try await storage.rowStore.update(
            table: sideTable, values: ["row_key": .text(spelling)],
            where: .eq(Column(table: sideTable, name: "id"), .uuid(PendingSkewQueue.entryID(for: record))))
        let after = try await tableSnapshot(storage, table: sideTable)
        #expect(changed == 1, "the relabel updated \(changed) entries, expected one")
        #expect(withoutRowKey(after) == withoutRowKey(before), "the relabel changed a column other than row_key")
        #expect(after != before, "the relabel did not change the stored row key")
    }

    /// The snapshot rows with the `row_key` column removed, so a relabel compares equal elsewhere.
    func withoutRowKey(_ rows: [[String]]) -> [[String]] {
        rows.map { $0.filter { !$0.hasPrefix("row_key=") } }.sorted { $0.joined() < $1.joined() }
    }
}
