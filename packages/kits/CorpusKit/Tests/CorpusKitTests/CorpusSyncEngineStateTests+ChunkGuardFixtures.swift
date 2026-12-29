// Past 150 lines: the chunk-guard setup for CorpusSyncEngineStateTests's tests; one file keeps the helpers its tests share.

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
    // MARK: - Chunk writes gated on the resolved lifecycle (S-259, SPEC § 13.4)

    /// The lifecycle cases exercised here: no engine record or a completed same-instance
    /// binding admits the write; intent, unbound initialization and unreadable state refuse it.
    enum ChunkGuardLifecycle: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// No engine record: never initialized, so the write is admitted.
        case noRecord
        /// Normal public initialization completed on this instance: admitted.
        case completedBound
        /// Durable intent left by an enable that was refused: operationally refused.
        case intentUnresolved
        /// Initialized on an earlier instance, reopened and not enabled here: operationally refused.
        case initializedUnbound
        /// A lifecycle row whose state text cannot be read: operationally refused.
        case unreadableRow

        var testDescription: String { rawValue }

        var admitsWrites: Bool { self == .noRecord || self == .completedBound }

        /// A normal public enable on this instance clears these refusals.
        var clearsOnEnable: Bool { self == .intentUnresolved || self == .initializedUnbound }
    }

    /// A receiver estate in one lifecycle, its chunks of `sourceS` held, the write spy every
    /// write goes through, and the sender rows a case delivers as sent.
    struct ChunkGuardFixture {
        let device: Device
        let spy: FaultingStorage
        let heldID: UUID
        let newRow: [String: TypedValue]
        let newerRow: [String: TypedValue]
    }

    /// The second sender source, a source the receiver never holds.
    static let guardSourceU = "source-U"
    static let guardTextU = "Harbour pilots guide tankers through the narrow channel."

    /// The receiver for `lifecycle` and its write spy. The completed-bound case enables
    /// through `spy`, so the inbound seam checks the same storage identity; the unbound
    /// case enables before reopen and leaves the reopened spy without a binding.
    func chunkGuardReceiver(
        _ lifecycle: ChunkGuardLifecycle
    ) async throws -> (device: Device, spy: FaultingStorage) {
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "chunk-guard")
        let device = try await makeDevice("guard-\(lifecycle.rawValue)")
        try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
        switch lifecycle {
        case .noRecord:
            return (device, FaultingStorage(wrapping: device.storage))
        case .completedBound:
            let spy = FaultingStorage(wrapping: device.storage)
            try await CorpusKitSync.enable(engine: FederationSyncEngine(), kind: .federation,
                                           manifest: manifest, storage: spy)
            return (device, spy)
        case .intentUnresolved:
            let spy = FaultingStorage(wrapping: device.storage)
            _ = await thrownError {
                try await CorpusKitSync.enable(engine: EnableRefusingEngine(), kind: .federation,
                                               manifest: manifest, storage: spy)
            }
            return (device, spy)
        case .initializedUnbound:
            let engine = FederationSyncEngine()
            try await CorpusKitSync.enable(engine: engine, kind: .federation,
                                           manifest: manifest, storage: device.storage)
            try await engine.disable()
            let reopened = try await reopen(device)
            return (reopened, FaultingStorage(wrapping: reopened.storage))
        case .unreadableRow:
            _ = try await device.storage.rowStore.upsert(table: "corpus_sync_engine_state", values: [
                "engine_kind": .text("federation"), "initialization_state": .text("suspended")
            ], conflictColumns: ["engine_kind"])
            return (device, FaultingStorage(wrapping: device.storage))
        }
    }

    /// The receiver fixture for `lifecycle`, with the held key and two sender rows: one for
    /// `sourceT` (never held by the receiver) and one for `guardSourceU`.
    func chunkGuardFixture(_ lifecycle: ChunkGuardLifecycle) async throws -> ChunkGuardFixture {
        let (device, spy) = try await chunkGuardReceiver(lifecycle)
        let heldIDs = try await chunkIDs(device.storage, source: sourceS)
        let heldID = try #require(heldIDs.first)
        let sender = try await makeDevice("guard-sender-\(lifecycle.rawValue)")
        try await sender.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
        try await sender.corpus.ingest(Self.guardTextU, sourceID: Self.guardSourceU, now: tIngest)
        let newRow = try #require(try await guardChunkRows(sender.storage, source: sourceT).first).values
        let newerRow = try #require(try await guardChunkRows(sender.storage, source: Self.guardSourceU).first).values
        return ChunkGuardFixture(device: device, spy: spy, heldID: heldID, newRow: newRow, newerRow: newerRow)
    }

    /// The chunk rows of `source` as a sender holds them, read for delivery as sent.
    func guardChunkRows(_ storage: any Storage, source: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
    }

    /// True for `StorageError.backendUnavailable`, the operational refusal of the lifecycle gate.
    func isOperationalRefusal(_ error: (any Error)?) -> Bool {
        if case .backendUnavailable? = error as? StorageError { return true }
        return false
    }

    /// True for `StorageError.constraintViolation`, the refusal of an id that is not a key.
    func isConstraintRefusal(_ error: (any Error)?) -> Bool {
        if case .constraintViolation? = error as? StorageError { return true }
        return false
    }

    /// The failure a caller-owned transaction block ends with, after its write.
    struct ChunkGuardRollback: Error {}

    /// Refused lifecycle: a new chunk and a held key, through direct and caller-owned
    /// transactions, in lower and mixed ASCII case, each throw `backendUnavailable`; a malformed
    /// or missing id throws `constraintViolation` first. No chunk write is attempted and every
    /// chunk row, text and hash included, is unchanged.
    func expectRefusedChunkWrites(_ fixture: ChunkGuardFixture) async throws {
        let seam = CorpusKitSync.inboundStorage(wrapping: fixture.spy)
        let before = try await tableSnapshot(fixture.device.storage, table: "chunks")
        let attempts = fixture.spy.writeCount(to: "chunks")
        let newRow = fixture.newRow
        let newerRow = fixture.newerRow
        let heldID = fixture.heldID

        let newDirect = await thrownError {
            _ = try await seam.rowStore.upsertSync(table: "chunks", values: newRow, conflictColumns: ["id"])
        }
        let newCaller = await thrownError {
            try await seam.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                _ = try await txn.rowStore.insertSync(table: "Chunks", values: newerRow)
            }
        }
        let heldDirect = await thrownError {
            _ = try await seam.rowStore.insertSync(table: "chunks", values: ["id": .uuid(heldID)])
        }
        let heldDirectUpsert = await thrownError {
            _ = try await seam.rowStore.upsertSync(
                table: "CHUNKS", values: ["id": .uuid(heldID)], conflictColumns: ["id"])
        }
        let heldCaller = await thrownError {
            try await seam.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                _ = try await txn.rowStore.upsertSync(
                    table: "Chunks", values: ["id": .uuid(heldID)], conflictColumns: ["id"])
            }
        }
        let braced = await thrownError {
            _ = try await seam.rowStore.upsertSync(table: "chunks", values: [
                "id": .text("{\(heldID.uuidString)}"), "source_id": .text(sourceS)
            ], conflictColumns: ["id"])
        }
        let missing = await thrownError {
            _ = try await seam.rowStore.insertSync(table: "chunks", values: ["source_id": .text(sourceS)])
        }

        #expect(isOperationalRefusal(newDirect),
                "a new chunk under a refused lifecycle was not refused operationally: \(String(describing: newDirect))")
        #expect(isOperationalRefusal(newCaller),
                "a new chunk in a caller transaction under a refused lifecycle was not refused: \(String(describing: newCaller))")
        #expect(isOperationalRefusal(heldDirect),
                "a held {id}-only insert under a refused lifecycle returned normally: \(String(describing: heldDirect))")
        #expect(isOperationalRefusal(heldDirectUpsert),
                "a held {id}-only upsert under a refused lifecycle returned normally: \(String(describing: heldDirectUpsert))")
        #expect(isOperationalRefusal(heldCaller),
                "a held {id}-only write in a caller transaction under a refused lifecycle returned normally: \(String(describing: heldCaller))")
        #expect(isConstraintRefusal(braced),
                "a braced id under a refused lifecycle was not refused as a constraint first: \(String(describing: braced))")
        #expect(isConstraintRefusal(missing),
                "a missing id under a refused lifecycle was not refused as a constraint first: \(String(describing: missing))")
        #expect(fixture.spy.writeCount(to: "chunks") == attempts,
                "a refused chunk write reached the backend (\(fixture.spy.writeCount(to: "chunks") - attempts) attempts)")
        #expect(try await tableSnapshot(fixture.device.storage, table: "chunks") == before,
                "a refused chunk write changed chunk rows")
    }

    /// Admitted lifecycle: a direct upsert attempts one new chunk write; a held key's
    /// `{id}`-only upsert in a caller-owned transaction is a no-op. A caller-owned insert
    /// is attempted and then rolled back by the caller's error, leaving no committed row.
    func expectAdmittedChunkWrites(_ fixture: ChunkGuardFixture) async throws {
        let seam = CorpusKitSync.inboundStorage(wrapping: fixture.spy)
        let newRow = fixture.newRow
        let newerRow = fixture.newerRow
        let heldID = fixture.heldID
        let attempts = fixture.spy.writeCount(to: "chunks")

        let newDirect = await thrownError {
            _ = try await seam.rowStore.upsertSync(table: "chunks", values: newRow, conflictColumns: ["id"])
        }
        #expect(newDirect == nil,
                "a new chunk under an admitting lifecycle was refused: \(String(describing: newDirect))")
        #expect(fixture.spy.writeCount(to: "chunks") == attempts + 1,
                "the new chunk was not written once (\(fixture.spy.writeCount(to: "chunks") - attempts) attempts)")
        let held = try await tableSnapshot(fixture.device.storage, table: "chunks")

        let heldCaller = await thrownError {
            try await seam.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                _ = try await txn.rowStore.upsertSync(
                    table: "CHUNKS", values: ["id": .uuid(heldID)], conflictColumns: ["id"])
            }
        }
        #expect(heldCaller == nil,
                "a held {id}-only write under an admitting lifecycle was refused: \(String(describing: heldCaller))")
        #expect(try await tableSnapshot(fixture.device.storage, table: "chunks") == held,
                "a held {id}-only write changed the held chunk row")

        let rollback = await thrownError {
            try await seam.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                _ = try await txn.rowStore.insertSync(table: "CHUNKS", values: newerRow)
                throw ChunkGuardRollback()
            }
        }
        #expect((rollback as? ChunkGuardRollback) != nil,
                "the caller-owned block did not end with its own failure: \(String(describing: rollback))")
        #expect(fixture.spy.writeCount(to: "chunks") == attempts + 2,
                "the caller-owned write was not attempted once (\(fixture.spy.writeCount(to: "chunks") - attempts) attempts in total)")
        #expect(try await tableSnapshot(fixture.device.storage, table: "chunks") == held,
                "the rolled-back caller-owned write left a committed chunk row")
        #expect(try await chunkIDs(fixture.device.storage, source: Self.guardSourceU).isEmpty,
                "the rolled-back caller-owned write committed a chunk of \(Self.guardSourceU)")
    }
}
