// Past 150 lines: the checkpoint and snapshot readers' sixteen cases, each a short row-in, value-or-error-out check of one reader pair.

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
    // MARK: Checkpoint and snapshot readers

    @Test func read_checkpoint_returns_nil_for_an_absent_key() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        let checkpoint = try await CorpusIngestAccountingSchema.readCheckpoint(
            scopeKind: "model", resourceID: "lsa-v1", from: storage.rowStore)
        #expect(checkpoint == nil)
    }

    @Test func read_checkpoint_returns_the_stored_model_fields() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, modelRow("lsa-v1", state: "retired", epoch: 7, revision: 9))
        let checkpoint = try await CorpusIngestAccountingSchema.readCheckpoint(
            scopeKind: "model", resourceID: "lsa-v1", from: storage.rowStore)
        #expect(checkpoint?.bootstrapVersion == 0)
        #expect(checkpoint?.accountingEpoch == 7)
        #expect(checkpoint?.revision == 9)
        #expect(checkpoint?.maintenanceState == "retired")
    }

    @Test func read_checkpoint_rejects_a_negative_counter_as_decoding_failure() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, modelRow("lsa-v1", state: "building", epoch: -1, revision: 1))
        await expectDecodingFailure {
            try await CorpusIngestAccountingSchema.readCheckpoint(
                scopeKind: "model", resourceID: "lsa-v1", from: storage.rowStore)
        }
    }

    @Test func read_checkpoint_reads_through_the_caller_transaction_alone() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        storage.outerHandleRefuses = true
        let epoch: Int64? = try await storage.transaction(isolation: .serializable) { txn in
            try await putCheckpoint(txn.rowStore, modelRow("lsa-v1", state: "building", epoch: 4, revision: 5))
            let checkpoint = try await CorpusIngestAccountingSchema.readCheckpoint(
                scopeKind: "model", resourceID: "lsa-v1", from: txn.rowStore)
            return checkpoint?.accountingEpoch
        }
        #expect(epoch == 4)
    }

    @Test func read_snapshot_on_an_empty_estate_throws_the_maintenance_guard() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    @Test func read_snapshot_with_model_rows_but_no_estate_is_decoding_failure() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, modelRow("m", state: "building", epoch: 3, revision: 4, bindings: Self.oneBinding))
        await expectDecodingFailure {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    @Test func read_snapshot_with_work_rows_but_no_estate_is_decoding_failure() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putWork(storage.rowStore, workRow())
        await expectDecodingFailure {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    @Test func read_snapshot_on_an_unbootstrapped_estate_throws_the_maintenance_guard() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(
            bootstrapVersion: 0, accountingEpoch: 0, revision: 0,
            maintenanceState: "unbootstrapped", snapshot: Data()))
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    /// An unbootstrapped model is not dropped from the inventory and is not
    /// reported as a zero token: the whole snapshot is refused.
    @Test func read_snapshot_with_an_unbootstrapped_model_row_throws_the_guard_without_filtering() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture())
        try await putCheckpoint(storage.rowStore, modelRow("lsa-v1", state: "unbootstrapped", epoch: 0, revision: 0))
        try await putCheckpoint(storage.rowStore, modelRow("random-indexing-v1", state: "building", epoch: 5, revision: 6, bindings: Self.oneBinding))
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    @Test func read_snapshot_includes_every_model_row_including_retired_sorted_by_raw_model_id() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(accountingEpoch: 1, revision: 2))
        try await putCheckpoint(storage.rowStore, modelRow("random-indexing-v1", state: "building", epoch: 5, revision: 6))
        try await putCheckpoint(storage.rowStore, modelRow("lsa-v1", state: "retired", epoch: 2, revision: 3))
        try await putCheckpoint(storage.rowStore, modelRow("ppmi-v1", state: "durable", epoch: 4, revision: 4))
        let snapshot = try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        let summary = snapshot.resources.map { "\($0.modelID):\($0.accountingEpoch):\($0.revision)" }
        #expect(summary == [
            "lsa-v1:2:3",
            "ppmi-v1:4:4",
            "random-indexing-v1:5:6",
        ])
    }

    @Test func read_snapshot_returns_the_exact_typed_tokens_for_a_positive_inventory() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(accountingEpoch: 1, revision: 2))
        try await putCheckpoint(storage.rowStore, modelRow("m", state: "building", epoch: 3, revision: 4, bindings: Self.oneBinding))
        let snapshot = try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        let expected = CorpusAccountingSnapshot(
            estateEpoch: 1,
            estateRevision: 2,
            resources: [Self.token("m", epoch: 3, revision: 4, bindings: [binding("v1", [1, 2])])])
        #expect(snapshot == expected)
    }

    /// The stored snapshot column is never a shortcut to the live tokens.
    @Test func read_snapshot_ignores_the_stored_snapshot_column() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        let stale = Self.snapshotFrame(
            estateEpoch: 7, estateRevision: 8,
            resources: [Self.resourceEntry(modelID: "m", epoch: 9, revision: 9, bindings: Array(Self.oneBinding))])
        try await putCheckpoint(storage.rowStore, CheckpointFixture(revision: 2, snapshot: Data(stale)))
        try await putCheckpoint(storage.rowStore, modelRow("m", state: "building", epoch: 3, revision: 4, bindings: Self.oneBinding))
        let snapshot = try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        #expect(snapshot.estateEpoch == 1)
        #expect(snapshot.estateRevision == 2)
        #expect(snapshot.resources.map(\.accountingEpoch) == [3])
    }

    @Test func read_snapshot_rejects_malformed_model_bindings_as_decoding_failure() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(accountingEpoch: 1, revision: 2))
        try await putCheckpoint(storage.rowStore, modelRow("m", state: "building", epoch: 3, revision: 4, bindings: Data([0x43, 0x49])))
        await expectDecodingFailure {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    @Test func read_snapshot_rejects_a_model_row_with_nonzero_last_admission_sequence() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(accountingEpoch: 1, revision: 2))
        var drifted = modelRow("m", state: "building", epoch: 3, revision: 4)
        drifted.lastAdmissionSequence = 5
        try await putCheckpoint(storage.rowStore, drifted)
        await expectDecodingFailure {
            try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
        }
    }

    @Test func read_snapshot_rejects_model_rows_with_corrupt_snapshot_frames() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(accountingEpoch: 1, revision: 2))
        for frame in corruptSnapshotFrames() {
            var corrupt = modelRow("m", state: "building", epoch: 3, revision: 4, bindings: Self.oneBinding)
            corrupt.snapshot = frame
            try await putCheckpoint(storage.rowStore, corrupt)
            await expectDecodingFailure {
                try await CorpusIngestAccountingSchema.readSnapshot(from: storage.rowStore)
            }
        }
    }

    @Test func read_snapshot_reads_through_the_caller_transaction_alone() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        storage.outerHandleRefuses = true
        let count: Int = try await storage.transaction(isolation: .serializable) { txn in
            try await putCheckpoint(txn.rowStore, CheckpointFixture())
            try await putCheckpoint(txn.rowStore, modelRow("m", state: "building", epoch: 3, revision: 4, bindings: Self.oneBinding))
            return try await CorpusIngestAccountingSchema.readSnapshot(from: txn.rowStore).resources.count
        }
        #expect(count == 1)
    }
}
