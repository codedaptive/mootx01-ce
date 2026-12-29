// FactDerivationAcceptanceSourceTests.swift
//
// Fact-derivation filters and status counts use an installed
// `FactDerivationAcceptanceSource` for the binding probe's estate-format branch
// and acceptance pointer, avoiding `glk_estate_format`, the `GLKEstateFormat`
// ledger and `derivation_acceptance`. Without a source they read those directly
// when needed; the static probe without a source also reads the format directly.
// Rust twin: `rust/tests/fact_derivation_acceptance_source_tests.rs`, paired by name (R-14).

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

@Suite("Fact-derivation reads go up through an installed acceptance source", .scratchDirectory)
struct FactDerivationAcceptanceSourceTests {

    let filedAt = Date(timeIntervalSince1970: 1_790_000_000)

    /// The fixture declaration of GLK's acceptance table: only the columns the binding read consults.
    private static let acceptanceSchema = SchemaDeclaration(kitID: "r305-derivation-fixture", version: 1, tables: [
        TableDeclaration(name: GLKOwned.acceptanceTable,
                         columns: [.text("work_key_digest"), .text("result_id"), .text("source_revision_digest")],
                         primaryKey: ["work_key_digest"]),
    ], indices: [])

    /// A schema unrelated to the probe, so the storage has a ledger to read.
    static let unrelatedSchema = SchemaDeclaration(kitID: "r305-unrelated", version: 1, tables: [
        TableDeclaration(name: "r305_items", columns: [.text("id")], primaryKey: ["id"]),
    ], indices: [])

    /// An estate on `storage` with the binding schema open, and the fixture
    /// acceptance table when `acceptanceTable` is set.
    func boundEstate(_ storage: any Storage, acceptanceTable: Bool) async throws -> Estate {
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "r305-owner"), now: filedAt)
        try await storage.open(schema: FactDerivationBindingStore.schemaDeclaration)
        if acceptanceTable { try await storage.open(schema: Self.acceptanceSchema) }
        return estate
    }

    /// One active drawer with `content`.
    func captureSource(_ estate: Estate, content: String) async throws -> Drawer {
        try await estate.capture(CaptureFrame(
            content: content, channel: .typed, room: "r305-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "r305-agent", embeddingModelID: "minilm-v6"
        ), now: filedAt)
    }

    /// Files a fact on `source` and publishes its binding under `tag`'s result, work key and revision.
    func bindFact(_ tag: String, object: String, source: Drawer, estate: Estate,
                          storage: any Storage) async throws -> BoundFact {
        let fact = KGFact(id: "r305-fact-\(tag)", subject: "ann", predicate: "works_at", object: object,
                          sourceDrawerID: source.id, sourceDigest: FactDerivationBindingStore.digest(source.content),
                          filedAt: filedAt)
        try await estate.store.addKGFact(fact)
        let context = FactDerivationPublicationContext(
            resultID: "r305-result-\(tag)", workKeyDigest: "r305-work-\(tag)",
            sourceRevisionDigest: "r305-revision-\(tag)", expectedContentKind: source.contentKind.rawValue)
        try await FactDerivationBindingStore.publish(
            context: context, facts: [fact],
            source: FactDerivationSourceGuard(sourceID: source.id, content: source.content,
                                              contentKind: source.contentKind.rawValue,
                                              adjectiveBitmap: 0, provenance: 0),
            rowStore: storage.rowStore)
        return BoundFact(fact: fact, context: context)
    }

    /// Writes `pointer` for `workKeyDigest` into the fixture acceptance table.
    func insertPointer(_ pointer: FactDerivationAcceptancePointer, workKeyDigest: String,
                               storage: any Storage) async throws {
        _ = try await storage.rowStore.insert(table: GLKOwned.acceptanceTable, values: [
            "work_key_digest": .text(workKeyDigest),
            "result_id": .text(pointer.resultID),
            "source_revision_digest": .text(pointer.sourceRevisionDigest),
        ])
    }
}
