// CompositeSchemaVersionTests.swift
// CompositeSchemaVersionTests: GLK composite schema version equals the sum of component versions.

import Testing
import Foundation
import SubstrateTypes
import EngramLib
import LocusKit
import SynapseKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Composite schema-version conformance (nullable entity ext slots ext-slot coupling)

@Suite("GLK composite schema version == sum of component versions", .scratchDirectory)
struct CompositeSchemaVersionTests {

    /// The composite version is the sum of the LIVE component declaration
    /// versions plus the two GLK-owned addends — computed here from those
    /// declarations, never restated as a magic number (stale-literal rule,
    /// GLK shared-content 1.1 P0; the layout itself is frozen structurally
    /// by `CompositeSchemaSignatureTests`). This guards the version coupling
    /// the Rust replication gate depends on: a drift between composite and
    /// the gate's expected value would let a fresh estate open at a version
    /// the gate rejects.
    @Test("composite version includes grant and matrix_snapshot tables and equals the component sum")
    func compositeVersionEqualsComponentSum() {
        // +grants addend, +matrix_snapshot addend = two GLK-owned table addends,
        // then the five fact-derivation, wing-lexicon and preferred-worker stores.
        let componentSum =
            LocusKitSchema.version
            + VectorStore.schemaDeclaration.version
            + VectorRepresentationClaims.schemaDeclaration.version
            + CorpusSchemaProfile.attachedDeclaration.version
            + EstateFormatStore.schemaDeclaration.version
            + 1  // grants
            + MatrixRecordStore.schemaDeclaration.version
            + DerivationStore.schemaDeclaration.version
            + FactDerivationBindingStore.schemaDeclaration.version
            + WingLexiconStore.payloadSchemaDeclaration.version
            + FactCanonicalValueStore.schemaDeclaration.version
            + PreferredWorkerStore.schemaDeclaration.version
        #expect(GeniusLocusKitSchema.version == componentSum)
        #expect(GeniusLocusKitSchema.estateSchemaDeclaration.version == componentSum)
        #expect(GeniusLocusKitSchema.replicationDeclaration.tables.contains { $0.name == "grants" })
        #expect(GeniusLocusKitSchema.replicationDeclaration.tables.contains { $0.name == "matrix_cells" })
    }

    private static let componentKitIDs = [
        "LocusKit", "SynapseKit", "SynapseKitClaims", "CorpusKitIndexState", "CorpusKitProviderCoverage",
        "CorpusKitProviderConfiguration", "InvertedIndexStore", "CorpusKitBasis", "CorpusKitCounts",
        "CorpusKitAttached", "GLKEstateFormat", "GeniusLocusKit.grants",
        "GeniusLocusKitMatrixRecords", "GeniusLocusKitDerivations", "LocusKitFactDerivations", "CorpusKitWingLexicon",
        "LocusKitCanonicalFactValues", "GeniusLocusKitPreferredWorker",
    ]

    @Test("a fresh store records every component's ledger row and the live composite version, and reopens")
    func freshEstateOpensAtCompositeVersion() async throws {
        let storage = makeInMemoryStorage()
        for _ in 0..<2 {
            try await GeniusLocusKitSchema.openEstateLayout(on: storage)
            for kitID in Self.componentKitIDs {
                #expect(try await storage.currentSchemaVersion(for: kitID) > 0, "\(kitID)")
            }
            #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKit") == GeniusLocusKitSchema.version)
            #expect(try await storage.rowStore.count(table: "grants", where: nil) == 0)
        }
    }

    @Test("an estate missing one component's ledger row is refused, and nothing is created", arguments: componentKitIDs)
    func missingComponentIsRefusedWithoutCreatingIt(_ missing: String) async throws {
        let storage = makeInMemoryStorage()
        let absent = try #require(GeniusLocusKitSchema.componentDeclarations.first { $0.kitID == missing })
        for component in GeniusLocusKitSchema.componentDeclarations where component.kitID != missing {
            try await storage.open(schema: component)
        }
        try await storage.open(schema: GeniusLocusKitSchema.estateSchemaDeclaration)

        await #expect(throws: EstateFormatError.migrationRequired(
            current: .v1_19, cause: .kitSchema(kit: missing, stored: 0, required: absent.version))) {
            try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        }
        #expect(try await storage.schemaLedgerVersion(for: missing) == .version(0))
        for table in absent.tables { #expect(try await !storage.tableExists(table.name), "\(table.name)") }
    }

    @Test("component tables without a component or composite ledger row require migration")
    func unledgeredTablesWithoutCompositeRequireMigration() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: SchemaDeclaration(
            kitID: "LegacyLocusKit", version: 1, tables: LocusKitSchema.schema.tables))
        await #expect(throws: EstateFormatError.migrationRequired(
            current: .v1_19, cause: .kitSchema(kit: "LocusKit", stored: 0, required: 25))) {
            try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        }
        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 0)
        #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKit") == 0)
    }

    @Test("the grant and matrix stores refuse a missing table only under the current composite, else create it",
          arguments: [(nil, true), (47, true), (GeniusLocusKitSchema.version, false)] as [(Int?, Bool)])
    func lazyStoreOpensCreateOnlyWithoutTheCurrentComposite(composite: Int?, creates: Bool) async throws {
        let storage = makeInMemoryStorage()
        if let composite {
            try await storage.open(schema: SchemaDeclaration(kitID: "GeniusLocusKit", version: composite, tables: []))
        }
        let stores: [(kit: String, required: Int, table: String, open: () async throws -> Void)] = [
            ("GeniusLocusKit.grants", LocusKitSchema.version + 1, "grants", { _ = try await GrantStore(existing: storage) }),
            ("GeniusLocusKitMatrixRecords", 2, "matrix_cells", { try await MatrixRecordStore(storage: storage).attach() }),
        ]
        for store in stores {
            var refusal: EstateFormatError?
            do { try await store.open() } catch let error as EstateFormatError { refusal = error }
            let refused = EstateFormatError.migrationRequired(
                current: .v1_19, cause: .kitSchema(kit: store.kit, stored: 0, required: store.required))
            #expect(refusal == (creates ? nil : refused))
            #expect(try await storage.tableExists(store.table) == creates, "\(store.table)")
        }
    }

    @Test("openExisting refuses a missing or older ledger row as migration required", arguments: [
        (nil, EstateFormatError.migrationRequired(current: .v1_19, cause: .kitSchema(kit: "TestKit", stored: 0, required: 3))),
        (2, EstateFormatError.migrationRequired(current: .v1_19, cause: .kitSchema(kit: "TestKit", stored: 2, required: 3))),
        (3, nil),
    ] as [(Int?, EstateFormatError?)])
    func openExistingMapsLedgerRefusals(stored: Int?, expected: EstateFormatError?) async throws {
        let tables = [TableDeclaration(name: "test_rows", columns: [.text("id", nullable: false)], primaryKey: ["id"])]
        let storage = makeInMemoryStorage()
        if let stored {
            try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: stored, tables: tables))
        }
        var refusal: EstateFormatError?
        do {
            try await GeniusLocusKitSchema.openExisting(
                SchemaDeclaration(kitID: "TestKit", version: 3, tables: tables), on: storage)
        } catch let error as EstateFormatError {
            refusal = error
        }
        #expect(refusal == expected)
        #expect(try await storage.currentSchemaVersion(for: "TestKit") == stored ?? 0)
    }
}
