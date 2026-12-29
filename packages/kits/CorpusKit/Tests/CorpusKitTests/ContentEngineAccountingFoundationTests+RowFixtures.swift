// Past 150 lines: the row fixtures and schema and ledger helpers for ContentEngineAccountingFoundationTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ContentEngineAccountingFoundationTests {
    // MARK: - Row fixtures

    /// One row of `corpus_ingest_checkpoints`, with the defaults of a ready estate marker.
    struct CheckpointFixture: Sendable {
        var scopeKind = "estate"
        var resourceID = ""
        var bootstrapVersion: Int64 = 1
        var accountingEpoch: Int64 = 1
        var revision: Int64 = 1
        var lastAdmissionSequence: Int64 = 0
        var maintenanceState = "ready"
        var modelVersions: Data = emptyBindings
        /// The stored snapshot frame. Nil means the valid metadata CIAT for this row's own
        /// epoch and revision, or empty bytes for an unbootstrapped row.
        var snapshot: Data?

        var storedSnapshot: Data {
            if let snapshot { return snapshot }
            guard maintenanceState != "unbootstrapped" else { return Data() }
            return snapshotFrame(estateEpoch: accountingEpoch, estateRevision: revision, resources: [])
        }
    }

    /// A model-scope checkpoint row. Its counters and state come from the caller.
    func modelRow(
        _ modelID: String,
        state: String,
        epoch: Int64,
        revision: Int64,
        bindings: Data = emptyBindings
    ) -> CheckpointFixture {
        CheckpointFixture(
            scopeKind: "model", resourceID: modelID, bootstrapVersion: 0,
            accountingEpoch: epoch, revision: revision, lastAdmissionSequence: 0,
            maintenanceState: state, modelVersions: bindings)
    }

    /// Snapshot frames that must each be refused as a decoding failure.
    func corruptSnapshotFrames() -> [Data] {
        let valid = Array(Self.emptySnapshotEstate1Rev1)
        var wrongMagic = valid
        wrongMagic[0] = 0x58
        var wrongVersion = valid
        wrongVersion[4] = 2
        let beyondBuffer = Self.snapshotFrame(
            estateEpoch: 1, estateRevision: 1, resources: [], declaredCount: 0xFFFF_FFFF)
        let corruptNested = Self.snapshotFrame(estateEpoch: 1, estateRevision: 1, resources: [
            Self.resourceEntry(modelID: "m", epoch: 3, revision: 4, bindings: Array(Self.oneBinding) + [0]),
        ])
        return [
            Data(wrongMagic),
            Data(wrongVersion),
            Data(valid + [0]),
            Data(valid.prefix(valid.count - 1)),
            beyondBuffer,
            corruptNested,
        ]
    }

    func putCheckpoint(_ rows: any RowStore, _ fixture: CheckpointFixture) async throws {
        _ = try await rows.upsert(
            table: "corpus_ingest_checkpoints",
            values: [
                "scope_kind": .text(fixture.scopeKind),
                "resource_id": .text(fixture.resourceID),
                "bootstrap_version": .int(fixture.bootstrapVersion),
                "accounting_epoch": .int(fixture.accountingEpoch),
                "revision": .int(fixture.revision),
                "last_admission_sequence": .int(fixture.lastAdmissionSequence),
                "maintenance_state": .text(fixture.maintenanceState),
                "model_versions": .blob(fixture.modelVersions),
                "snapshot": .blob(fixture.storedSnapshot),
                "updated_at": .timestamp(Self.fixedNow),
            ],
            conflictColumns: ["scope_kind", "resource_id"])
    }

    /// A `corpus_ingest_work` row carrying the contract's column names.
    func workRow(
        chunkID: String = validChunkID,
        sourceID: String = "estate-drawer-1",
        stamp: Data = stampBytes,
        writeInstant: TypedValue = .timestamp(fixedNow),
        admissionEpoch: Int64 = 1,
        admissionSequence: Int64 = 2,
        requirements: Int64 = 1,
        keywordEpoch: Int64 = 0,
        keywordSequence: Int64 = 0,
        lifecycle: Int64 = 1
    ) -> StorageRow {
        StorageRow(values: [
            "chunk_id": .text(chunkID),
            "source_id": .text(sourceID),
            "stamp": .blob(stamp),
            "original_write_instant": writeInstant,
            "admission_epoch": .int(admissionEpoch),
            "admission_sequence": .int(admissionSequence),
            "requirements_bitmap": .int(requirements),
            "keyword_epoch": .int(keywordEpoch),
            "keyword_admission_sequence": .int(keywordSequence),
            "lifecycle_bitmap": .int(lifecycle),
        ])
    }

    /// A `corpus_ingest_model_work` row carrying the contract's column names.
    func modelWorkRow(
        chunkID: String = validChunkID,
        modelID: String = "random-indexing-v1",
        modelVersion: String = "1.1.0",
        accountingEpoch: Int64 = 1,
        admissionSequence: Int64 = 2,
        requirements: Int64 = 1,
        representation: Int64 = 1,
        basisGeneration: Int64 = 0,
        basisDigest: TypedValue = .null,
        codecIdentity: TypedValue = .blob(Data([1, 2])),
        derived: Int64 = 0,
        derivedSequence: Int64 = 0,
        payment: Int64 = 0,
        paidSequence: Int64 = 0,
        paymentRevision: Int64 = 0
    ) -> StorageRow {
        StorageRow(values: [
            "chunk_id": .text(chunkID),
            "model_id": .text(modelID),
            "model_version": .text(modelVersion),
            "accounting_epoch": .int(accountingEpoch),
            "admission_sequence": .int(admissionSequence),
            "requirements_bitmap": .int(requirements),
            "representation_bitmap": .int(representation),
            "basis_generation": .int(basisGeneration),
            "basis_digest": basisDigest,
            "codec_identity": codecIdentity,
            "derived_bitmap": .int(derived),
            "derived_admission_sequence": .int(derivedSequence),
            "payment_bitmap": .int(payment),
            "paid_admission_sequence": .int(paidSequence),
            "payment_revision": .int(paymentRevision),
        ])
    }

    func putWork(_ rows: any RowStore, _ row: StorageRow) async throws {
        _ = try await rows.upsert(table: "corpus_ingest_work", values: row.values, conflictColumns: ["chunk_id"])
    }

    /// A copy of `base` with one column replaced.
    func rowSetting(_ base: StorageRow, _ column: String, to value: TypedValue) -> StorageRow {
        var values = base.values
        values[column] = value
        return StorageRow(values: values)
    }

    // MARK: - Schema and ledger helpers

    func tableNamed(_ name: String) -> TableDeclaration? {
        CorpusIngestAccountingSchema.schemaDeclaration.tables.first { $0.name == name }
    }

    /// Each column as "name type notnull|nullable", in declaration order.
    func columnSummary(_ table: TableDeclaration) -> [String] {
        table.columns.map { column in
            let nullability = column.nullable ? "nullable" : "notnull"
            return "\(column.name) \(column.type.rawValue) \(nullability)"
        }
    }

    func binding(_ modelVersion: String, _ codec: [UInt8]) -> CorpusAccountingVersionBinding {
        CorpusAccountingVersionBinding(modelVersion: modelVersion, codecIdentity: Data(codec))
    }

    static func token(
        _ modelID: String,
        epoch: Int64,
        revision: Int64,
        bindings: [CorpusAccountingVersionBinding] = []
    ) -> CorpusAccountingResourceToken {
        CorpusAccountingResourceToken(
            modelID: modelID, accountingEpoch: epoch, revision: revision, modelVersions: bindings)
    }
}
