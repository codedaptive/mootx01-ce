// Past 150 lines: the basis load and restore seam through the caller transaction (multi-part reassembly, malformed rows, the noncanonical timestamp tables, the joint rollback); eight tests of one seam.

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
    /// LSA has no term decomposition: its counts travel as one blob through the same seam.
    @Test func lsa_counts_restore_membership_through_the_caller_transaction() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let lsa = trainedLsa()
        try #require(lsa.countsVocabularySize > 0)
        storage.outerHandleRefuses = true

        let restored: Data? = try await storage.transaction(isolation: .serializable) { txn in
            try await counts.persistCounts(
                provider: lsa, modelID: lsa.modelID, modelVersion: lsa.modelVersion,
                documentCount: 3, vocabSize: lsa.countsVocabularySize, updatedAt: Self.fixedNow,
                into: txn.rowStore)
            let fresh = LsaProvider()
            let found = try await counts.restoreCounts(
                into: fresh, modelID: lsa.modelID, modelVersion: lsa.modelVersion, from: txn.rowStore)
            return found ? fresh.serializeCounts() : nil
        }
        #expect(restored == lsa.serializeCounts())
    }

    @Test func basis_restore_reassembles_multipart_rows_from_the_caller_transaction() async throws {
        let storage = try await Self.migratedStorage(BasisStore.schemaDeclaration)
        let basis = BasisStore(storage: storage, chunkByteLimit: 16)
        let blob = Data((0..<40).map { UInt8(truncatingIfNeeded: $0 % 251) })
        storage.outerHandleRefuses = true

        let restored: (basis: Data?, parts: Int) = try await storage.transaction(isolation: .serializable) { txn in
            try await basis.upsert(PersistedBasis(
                modelID: "m", modelVersion: "1", basis: blob, trainedAt: Self.fixedNow, trainedChunkCount: 2),
                into: txn.rowStore)
            let loaded = try await basis.load(modelID: "m", modelVersion: "1", from: txn.rowStore)
            let parts = try await txn.rowStore.count(table: "corpus_provider_basis", where: nil)
            return (loaded?.basis, parts)
        }
        #expect(restored.basis == blob)
        #expect(restored.parts == 3)
    }

    @Test func basis_load_reads_inside_a_transaction() async throws {
        let storage = try await Self.migratedStorage(BasisStore.schemaDeclaration)
        let basis = BasisStore(storage: storage, chunkByteLimit: 16)
        let blob = Data((0..<40).map { UInt8(truncatingIfNeeded: $0 % 251) })
        try await basis.upsert(PersistedBasis(
            modelID: "m", modelVersion: "1", basis: blob, trainedAt: Self.fixedNow, trainedChunkCount: 2))
        storage.outerHandleRefuses = true
        storage.events.clear()

        let loaded = try await basis.load(modelID: "m", modelVersion: "1")
        let absent = try await basis.load(modelID: "missing", modelVersion: "1")
        #expect(loaded?.basis == blob)
        #expect(absent == nil)
        #expect(storage.events.all.contains("transaction"))
    }

    @Test func basis_load_with_malformed_trained_at_returns_nil() async throws {
        let storage = try await Self.migratedStorage(BasisStore.schemaDeclaration)
        let basis = BasisStore(storage: storage)
        _ = try await storage.rowStore.insert(table: "corpus_provider_basis", values: [
            "model_id": .text("m"),
            "model_version": .text("1"),
            "part_index": .int(0),
            "basis": .blob(Data([1, 2, 3])),
            "trained_at": .timestamp(Self.fixedNow),
            "trained_chunk_count": .int(1),
        ])
        // The stored timestamp is valid, because the strict SQLite decoder rejects malformed
        // text before BasisStore sees the row. The decorator hands BasisStore the malformed value.
        let loaded = try await basis.load(
            modelID: "m", modelVersion: "1",
            from: ReturnedValueRowStore(
                inner: storage.rowStore, targetTable: "corpus_provider_basis",
                column: "trained_at", value: .text("not-a-timestamp")))
        #expect(loaded == nil)
    }

    /// Work rows persist `original_write_instant` as TEXT, and only the canonical accept set is read.
    @Test(arguments: noncanonicalTimestampForms)
    func timestamp_text_work_rejects_noncanonical_forms(text: String) async throws {
        try CorpusIngestAccountingSchema.validateWorkRow(workRow(writeInstant: .text(Self.canonicalTimestampControl)))
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(writeInstant: .text(text)))
        }
    }

    /// The checkpoint's `updated_at` is read as a semantic value: the stored timestamp is valid, and
    /// the returned row carries the malformed text.
    @Test(arguments: noncanonicalTimestampForms)
    func timestamp_text_checkpoint_rejects_noncanonical_forms(text: String) async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture())
        let canonical = ReturnedValueRowStore(
            inner: storage.rowStore, targetTable: "corpus_ingest_checkpoints",
            column: "updated_at", value: .text(Self.canonicalTimestampControl))
        let checkpoint = try await CorpusIngestAccountingSchema.readCheckpoint(
            scopeKind: "estate", resourceID: "", from: canonical)
        #expect(checkpoint?.maintenanceState == "ready")
        let malformed = ReturnedValueRowStore(
            inner: storage.rowStore, targetTable: "corpus_ingest_checkpoints",
            column: "updated_at", value: .text(text))
        await expectDecodingFailure {
            try await CorpusIngestAccountingSchema.readCheckpoint(
                scopeKind: "estate", resourceID: "", from: malformed)
        }
    }

    @Test func basis_load_with_a_malformed_part_column_returns_nil() async throws {
        let storage = try await Self.migratedStorage(BasisStore.schemaDeclaration)
        let basis = BasisStore(storage: storage)
        _ = try await storage.rowStore.insert(table: "corpus_provider_basis", values: [
            "model_id": .text("m"),
            "model_version": .text("1"),
            "part_index": .int(0),
            "basis": .text("not bytes"),
            "trained_at": .timestamp(Self.fixedNow),
            "trained_chunk_count": .int(1),
        ])
        let loaded = try await basis.load(modelID: "m", modelVersion: "1", from: storage.rowStore)
        #expect(loaded == nil)
    }

    /// A caller transaction that fails after the counts, basis and checkpoint writes
    /// leaves the previously committed rows exactly as they were.
    @Test func counts_basis_and_checkpoint_roll_back_together_when_the_caller_transaction_fails() async throws {
        let storage = try await Self.migratedStorage(
            CorpusProviderCountsStore.schemaDeclaration,
            BasisStore.schemaDeclaration,
            CorpusIngestAccountingSchema.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let basis = BasisStore(storage: storage)
        let old = trainedRandomIndexing(["river stone lamp harbor signal"])
        let new = trainedRandomIndexing(["orchard copper meadow signal river", "stone harbor lamp copper orchard"])

        try await counts.persistCounts(
            provider: old, modelID: old.modelID, modelVersion: old.modelVersion,
            documentCount: 1, vocabSize: old.countsVocabularySize, updatedAt: Self.fixedNow,
            into: storage.rowStore)
        try await basis.upsert(PersistedBasis(
            modelID: old.modelID, modelVersion: old.modelVersion, basis: old.serializeBasis(),
            trainedAt: Self.fixedNow, trainedChunkCount: 1))
        try await putCheckpoint(storage.rowStore, CheckpointFixture(accountingEpoch: 1, revision: 1))
        let countsBefore = try await countsState(storage, counts, modelID: old.modelID, modelVersion: old.modelVersion)
        let basisBefore = try await basis.load(modelID: old.modelID, modelVersion: old.modelVersion)

        await expectCorpusError(.storeUnavailable("injected after the publication writes")) {
            try await storage.transaction(isolation: .serializable) { txn in
                try await counts.persistCounts(
                    provider: new, modelID: new.modelID, modelVersion: new.modelVersion,
                    documentCount: 2, vocabSize: new.countsVocabularySize, updatedAt: Self.fixedNow,
                    into: txn.rowStore)
                try await basis.upsert(PersistedBasis(
                    modelID: new.modelID, modelVersion: new.modelVersion, basis: new.serializeBasis(),
                    trainedAt: Self.fixedNow, trainedChunkCount: 2), into: txn.rowStore)
                try await putCheckpoint(txn.rowStore, CheckpointFixture(accountingEpoch: 2, revision: 2))
                throw CorpusKitError.storeUnavailable("injected after the publication writes")
            }
        }

        let countsAfter = try await countsState(storage, counts, modelID: old.modelID, modelVersion: old.modelVersion)
        let basisAfter = try await basis.load(modelID: old.modelID, modelVersion: old.modelVersion)
        let checkpoint = try await CorpusIngestAccountingSchema.readCheckpoint(
            scopeKind: "estate", resourceID: "", from: storage.rowStore)
        #expect(countsAfter == countsBefore)
        #expect(basisAfter?.basis == basisBefore?.basis)
        #expect(checkpoint?.accountingEpoch == 1)
    }
}
