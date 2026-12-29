import ConvergenceKit
import ConvergenceKitFederation
import Foundation
import PersistenceKit

/// Composition-owned lifecycle rows, independent of any engine's side declaration.
public actor CorpusSyncEngineStateStore {
    static let tableName = "corpus_sync_engine_state"
    package static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitSyncEngineState", version: 1,
        tables: [TableDeclaration(name: tableName,
            columns: [.text("engine_kind", nullable: false), .text("initialization_state", nullable: false)],
            primaryKey: ["engine_kind"])], indices: [])
    private let storage: any Storage

    public static func openForStorage(storage: any Storage) async throws -> CorpusSyncEngineStateStore {
        try await CorpusSchemaGate.openCurrent(
            storage: storage, declarations: [schemaDeclaration], formerKitIDs: [])
        return CorpusSyncEngineStateStore(storage: storage)
    }

    private init(storage: any Storage) { self.storage = storage }

    /// The recorded state, or nil for an engine never initialized by this composition.
    public func state(for kind: CorpusSyncEngineKind) async throws -> CorpusSyncEngineInitializationState? {
        try await Self.states(in: storage.rowStore)[kind]
    }

    static func states(in rows: any RowStore) async throws -> [CorpusSyncEngineKind: CorpusSyncEngineInitializationState] {
        let held = try await rows.query(table: tableName, where: nil, orderBy: [], limit: nil, offset: nil)
        var states: [CorpusSyncEngineKind: CorpusSyncEngineInitializationState] = [:]
        for row in held {
            guard case let .text(kindText)? = row["engine_kind"], let kind = CorpusSyncEngineKind(rawValue: kindText),
                  case let .text(stateText)? = row["initialization_state"],
                  let state = CorpusSyncEngineInitializationState(rawValue: stateText) else {
                throw StorageError.backendUnavailable(reason: "corpus_sync_engine_state: unreadable lifecycle row")
            }
            states[kind] = state
        }
        return states
    }

    func begin(_ kind: CorpusSyncEngineKind) async throws {
        try await storage.transaction(isolation: .serializable) { txn in
            guard try await Self.states(in: txn.rowStore)[kind] != .initialized else { return }
            try await Self.write(.initializationIntent, kind: kind, rows: txn.rowStore)
        }
    }

    func finalize(_ kind: CorpusSyncEngineKind) async throws {
        try await Self.write(.initialized, kind: kind, rows: storage.rowStore)
    }

    private static func write(_ state: CorpusSyncEngineInitializationState, kind: CorpusSyncEngineKind,
                              rows: any RowStore) async throws {
        _ = try await rows.upsert(table: tableName, values: [
            "engine_kind": .text(kind.rawValue), "initialization_state": .text(state.rawValue)
        ], conflictColumns: ["engine_kind"])
    }

    /// Validate lifecycle and same-instance registration before touching engine-owned
    /// queues. On re-enable, inbound replay follows the engine's public schema registration;
    /// ordinary expunge requires the completed normal public enable on this instance.
    static func initializedKinds(in rows: any RowStore, storage: any Storage,
                                 duringInbound: Bool = false) async throws -> [CorpusSyncEngineKind] {
        let states = try await states(in: rows)
        for (kind, state) in states {
            guard state == .initialized,
                  try CorpusSyncEngineBindings.contains(kind, storage: storage, duringInbound: duringInbound) else {
                throw StorageError.backendUnavailable(
                    reason: "\(kind.rawValue) requires a successful normal public initialization on this storage instance; retry enable")
            }
        }
        return CorpusSyncEngineKind.allCases.filter { states[$0] == .initialized }
    }

    /// Drop outbox payloads, fence exact covered keys and retire their pending-skew rows
    /// in every initialized backend, even when disabled. Errors propagate to the caller's
    /// transaction so retirement and erasure roll back together. No schema probe or ensure runs.
    static func fence(_ keys: [UUID], kinds: [CorpusSyncEngineKind], in txn: any StorageTransaction) async throws {
        // Two stored text spellings per UUID plus the table-name binding must stay below 900.
        let keysPerBatch = 449
        for kind in kinds {
            for start in stride(from: 0, to: keys.count, by: keysPerBatch) {
                let batch = Array(keys[start..<min(start + keysPerBatch, keys.count)])
                switch kind {
                case .cloudKit:
                    _ = try await OutboxStore.deleteEntries(tableName: "chunks", rowKeys: batch, in: txn)
                    _ = try await OutboundFenceStore.fenceEntries(
                        tableName: "chunks", rowKeys: batch, in: txn, sideTable: CKSideSchema.outboundFenceTable)
                    _ = try await PendingSkewQueue.deleteEntries(
                        tableName: "chunks", rowKeys: batch, in: txn, sideTable: CKSideSchema.pendingSkewTable)
                case .federation:
                    _ = try await FedOutboxStore.deleteEntries(
                        tableName: "chunks", rowKeys: batch, in: txn, table: FederationSyncEngine.outboxTable)
                    _ = try await OutboundFenceStore.fenceEntries(
                        tableName: "chunks", rowKeys: batch, in: txn, sideTable: FederationSyncEngine.outboundFenceTable)
                    _ = try await PendingSkewQueue.deleteEntries(
                        tableName: "chunks", rowKeys: batch, in: txn, sideTable: FederationSyncEngine.pendingSkewTable)
                }
            }
        }
    }
}
