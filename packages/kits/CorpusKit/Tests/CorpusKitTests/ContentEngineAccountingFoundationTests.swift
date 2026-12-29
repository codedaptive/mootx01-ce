// ContentEngineAccountingFoundationTests.swift
//
// Tests for the internal ingest-accounting metadata and the counts and basis seams.
//
// Pinned here:
//   - the single local, nonreplicated v1 declaration `CorpusKitIngestWork`;
//   - the nonmutating marker reader and the checkpoint and snapshot readers,
//     which take the caller's handle and never register, migrate or write;
//   - the CIMV and CIAT frames, byte for byte, against the contract vectors;
//   - the pure counter successor, the snapshot token comparison and the row
//     validators;
//   - the counts and basis seams, driven by real RandomIndexing and LSA
//     providers on a real SQLite file: restore through a caller transaction,
//     the public wrappers unchanged, and reset rollback at every delete.
//
// No bootstrap entry, checkpoint writer, epoch allocator, token advance, READY
// publisher or resident acknowledgment is implemented by these helpers.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Suite

@Suite("ContentEngineAccountingFoundationTests", .scratchDirectory)
struct ContentEngineAccountingFoundationTests {

    // MARK: Declaration

    @Test func schema_declares_one_v1_kit_with_three_tables_in_contract_order() {
        let schema = CorpusIngestAccountingSchema.schemaDeclaration
        #expect(schema.kitID == Self.accountingKit)
        #expect(schema.version == 1)
        #expect(schema.tables.map(\.name) == Self.accountingTables)
        #expect(schema.indices.isEmpty)
        #expect(schema.migrations.isEmpty)
    }

    @Test func work_table_declares_contract_columns_types_nullability_and_key() throws {
        let table = try #require(tableNamed("corpus_ingest_work"))
        #expect(columnSummary(table) == [
            "chunk_id text notnull",
            "source_id text notnull",
            "stamp blob notnull",
            "original_write_instant timestamp notnull",
            "admission_epoch int notnull",
            "admission_sequence int notnull",
            "requirements_bitmap int notnull",
            "keyword_epoch int notnull",
            "keyword_admission_sequence int notnull",
            "lifecycle_bitmap int notnull",
        ])
        #expect(table.primaryKey == ["chunk_id"])
        #expect(table.uniqueConstraints.isEmpty)
        #expect(table.generatedColumns.isEmpty)
    }

    @Test func model_work_table_declares_contract_columns_types_nullability_and_key() throws {
        let table = try #require(tableNamed("corpus_ingest_model_work"))
        #expect(columnSummary(table) == [
            "chunk_id text notnull",
            "model_id text notnull",
            "model_version text notnull",
            "accounting_epoch int notnull",
            "admission_sequence int notnull",
            "requirements_bitmap int notnull",
            "representation_bitmap int notnull",
            "basis_generation int notnull",
            "basis_digest text nullable",
            "codec_identity blob nullable",
            "derived_bitmap int notnull",
            "derived_admission_sequence int notnull",
            "payment_bitmap int notnull",
            "paid_admission_sequence int notnull",
            "payment_revision int notnull",
        ])
        #expect(table.primaryKey == ["chunk_id", "model_id", "model_version", "accounting_epoch"])
        #expect(table.uniqueConstraints.isEmpty)
    }

    @Test func checkpoint_table_declares_contract_columns_types_nullability_and_key() throws {
        let table = try #require(tableNamed("corpus_ingest_checkpoints"))
        #expect(columnSummary(table) == [
            "scope_kind text notnull",
            "resource_id text notnull",
            "bootstrap_version int notnull",
            "accounting_epoch int notnull",
            "revision int notnull",
            "last_admission_sequence int notnull",
            "maintenance_state text notnull",
            "model_versions blob notnull",
            "snapshot blob notnull",
            "updated_at timestamp notnull",
        ])
        #expect(table.primaryKey == ["scope_kind", "resource_id"])
        #expect(table.uniqueConstraints.isEmpty)
    }

    @Test func schema_has_no_float_bool_owner_or_canonical_text_columns() {
        let forbiddenNames: Set<String> = [
            "text", "content", "canonical_text", "content_text", "content_hash",
            "destroyed_hash", "destroyed_digest", "hash",
        ]
        for table in CorpusIngestAccountingSchema.schemaDeclaration.tables {
            for column in table.columns {
                #expect(column.type != .float, "\(table.name).\(column.name) must not be REAL")
                #expect(column.type != .bool, "\(table.name).\(column.name) must not be a stored Bool")
                #expect(!forbiddenNames.contains(column.name), "\(table.name).\(column.name) carries canonical text or a destroyed hash")
                #expect(!column.name.contains("owner"), "\(table.name).\(column.name) is a composition owner column")
            }
        }
    }

    @Test func attached_profile_declares_no_accounting_table() {
        let names = Set(CorpusSchemaProfile.attachedComponentDeclarations.flatMap(\.tables).map(\.name))
        #expect(names.isDisjoint(with: Self.accountingTables))
        #expect(names.isDisjoint(with: CorpusSchemaProfile.attachedExcludedTables))
    }

    @Test func existing_sync_manifest_names_no_accounting_table() {
        let names = CorpusKitSync.manifest(zoneIdentifier: "zone").tables.map(\.name)
        #expect(names == ["chunks", CorpusErasureStore.tableName])
        let overlap = names.filter { Self.accountingTables.contains($0) }
        #expect(overlap.isEmpty)
    }

    @Test func nullability_is_enforced_by_the_declared_schema_for_work_rows() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        let withoutLifecycle = rowSetting(workRow(), "lifecycle_bitmap", to: .null)
        await expectAnyError {
            _ = try await storage.rowStore.insert(table: "corpus_ingest_work", values: withoutLifecycle.values)
        }
    }

    @Test func model_work_codec_and_digest_columns_accept_null() async throws {
        let storage = try await Self.migratedStorage(CorpusIngestAccountingSchema.schemaDeclaration)
        let stateless = modelWorkRow(requirements: 2, codecIdentity: .null)
        _ = try await storage.rowStore.insert(table: "corpus_ingest_model_work", values: stateless.values)
        let count = try await storage.rowStore.count(table: "corpus_ingest_model_work", where: nil)
        #expect(count == 1)
    }
}
