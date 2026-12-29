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
    // MARK: Marker reader

    @Test func absent_ledger_needs_bootstrap_and_reads_no_rows() async throws {
        let storage = try await Self.migratedStorage()
        let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(needed)
        #expect(storage.events.all == ["schemaLedgerVersion \(Self.accountingKit)"])
    }

    @Test func ledger_with_no_row_for_the_kit_needs_bootstrap_without_a_row_query() async throws {
        let storage = try await Self.migratedStorage(BasisStore.schemaDeclaration)
        storage.events.clear()
        let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(needed)
        #expect(storage.events.all == ["schemaLedgerVersion \(Self.accountingKit)"])
    }

    @Test func registered_ledger_without_a_marker_needs_bootstrap() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        storage.events.clear()
        let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(needed)
        #expect(storage.events.all.allSatisfy(isReadOnlyReaderEvent))
    }

    @Test func reader_never_registers_the_declaration() async throws {
        let storage = try await Self.migratedStorage()
        _ = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        let version = try await storage.schemaLedgerVersion(for: Self.accountingKit)
        #expect(version == .absent)
        let registrationCalls = storage.events.all.filter { $0.hasPrefix("migrate") || $0.hasPrefix("open") }
        #expect(registrationCalls.isEmpty)
    }

    @Test func unbootstrapped_estate_row_needs_bootstrap() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(
            bootstrapVersion: 0, accountingEpoch: 0, revision: 0,
            maintenanceState: "unbootstrapped", snapshot: Data()))
        let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(needed)
    }

    @Test(arguments: ["building", "durable", "retired"])
    func incomplete_estate_marker_states_need_bootstrap(state: String) async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture(
            bootstrapVersion: 0, accountingEpoch: 1, revision: 1, maintenanceState: state))
        let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(needed)
    }

    /// The reader is structural only. A stored READY row is not resident proof: the
    /// reader checks no resident state, so this answers false from the row alone.
    @Test func synthetic_structural_ready_marker_reads_as_not_needed() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture())
        let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(needed == false)
    }

    @Test func reader_performs_only_ledger_and_checkpoint_reads_on_a_ready_marker() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        try await putCheckpoint(storage.rowStore, CheckpointFixture())
        storage.events.clear()
        _ = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        #expect(storage.events.all.allSatisfy(isReadOnlyReaderEvent))
        #expect(storage.events.all.contains("read corpus_ingest_checkpoints"))
    }

    /// Each malformed estate row is refused with a decoding failure; none reads as needed.
    @Test func malformed_estate_rows_are_decoding_failures_not_needed() async throws {
        for malformation in EstateMalformation.allCases {
            let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
            try await putCheckpoint(storage.rowStore, malformation.fixture)
            do {
                let needed = try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
                Issue.record("\(malformation): expected decodingFailure, got needed=\(needed)")
            } catch let error as CorpusKitError {
                guard case .decodingFailure = error else {
                    Issue.record("\(malformation): expected decodingFailure, got \(error)")
                    continue
                }
            } catch {
                Issue.record("\(malformation): expected decodingFailure, got \(error)")
            }
        }
    }

    @Test func unsupported_ledger_version_propagates_instead_of_needing_bootstrap() async throws {
        let storage = try await Self.migratedStorage(SchemaDeclaration(
            kitID: Self.accountingKit,
            version: 2,
            tables: CorpusIngestAccountingSchema.schemaDeclaration.tables,
            indices: [],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [])]))
        await expectAnyError {
            try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        }
    }

    @Test func corrupt_estate_snapshot_frames_are_decoding_failures_not_needed() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        for frame in corruptSnapshotFrames() {
            try await putCheckpoint(storage.rowStore, CheckpointFixture(snapshot: frame))
            await expectDecodingFailure {
                try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
            }
        }
    }

    @Test func checkpoint_read_failure_propagates_instead_of_needing_bootstrap() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        storage.failReadTable = "corpus_ingest_checkpoints"
        await expectAnyError {
            try await CorpusIngestAccountingSchema.bootstrapNeeded(storage: storage)
        }
    }
}
