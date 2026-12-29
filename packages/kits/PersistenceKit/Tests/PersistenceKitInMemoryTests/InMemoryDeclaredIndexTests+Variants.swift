// InMemoryDeclaredIndexTests+Variants.swift
//
// InMemoryDeclaredIndexTests: absent and keyless tables, uuid operands, unique and
// partial indexes, rollback and the dataset store. The suite and its fixtures are in InMemoryDeclaredIndexTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryDeclaredIndexTests {

    @Test func declaredIndexOnAbsentTableIsSkipped() async throws {
        let storage = makeStorage()
        try await openDocs(storage, indices: [
            sourceIndex,
            IndexDeclaration(name: "ix_ghost_x", table: "ghost", columns: ["x"]),
        ])
        #expect(try await storage.tableExists("ghost") == false)
        for i in 0..<8 { _ = try await storage.rowStore.insert(table: "docs", values: docRow(i)) }
        let (_, visited) = try await queryVisits(storage, source("s1"))
        #expect(visited == 2)
    }

    @Test func keylessTableWithDeclaredIndex() async throws {
        let storage = makeStorage()
        let logs = TableDeclaration(name: "logs", columns: [.text("source_id"), .int("n")], primaryKey: [])
        try await storage.open(schema: SchemaDeclaration(
            kitID: kit, version: 1, tables: [logs],
            indices: [IndexDeclaration(name: "ix_logs_source", table: "logs", columns: ["source_id"])]
        ))
        for i in 0..<8 {
            _ = try await storage.rowStore.insert(table: "logs", values: ["source_id": .text("s\(i / 2)"), "n": .int(Int64(i))])
        }
        let p = StoragePredicate.eq(col("source_id", "logs"), .text("s1"))
        let (rows, visited) = try await queryVisits(storage, p, table: "logs")
        #expect(rows.count == 2)
        #expect(visited == 2)
        #expect(rows == (try await queried(storage, .or([p]), table: "logs")))
    }

    /// A `.uuid` operand finds the row holding its uppercase text and not the
    /// row holding the lowercase spelling, as the comparator does.
    @Test func uuidOperandFindsUppercaseTextOnly() async throws {
        let storage = makeStorage()
        let refs = TableDeclaration(name: "refs", columns: [.text("id"), .text("ref")], primaryKey: ["id"])
        try await storage.open(schema: SchemaDeclaration(
            kitID: kit, version: 1, tables: [refs],
            indices: [IndexDeclaration(name: "ix_refs_ref", table: "refs", columns: ["ref"])]
        ))
        let u = UUID(uuid: (0x00, 0x00, 0xA0, 0x00, 0x00, 0x00, 0x40, 0x00,
                            0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBC, 0x01))
        _ = try await storage.rowStore.insert(table: "refs", values: ["id": .text("upper"), "ref": .text(u.uuidString)])
        _ = try await storage.rowStore.insert(table: "refs", values: ["id": .text("lower"), "ref": .text(u.uuidString.lowercased())])
        for i in 0..<6 {
            _ = try await storage.rowStore.insert(table: "refs", values: ["id": .text("o\(i)"), "ref": .text("r\(i)")])
        }
        let p = StoragePredicate.eq(col("ref", "refs"), .uuid(u))
        let (rows, visited) = try await queryVisits(storage, p, table: "refs")
        #expect(ids(rows) == ["upper"])
        #expect(visited == 1)
        #expect(rows == (try await queried(storage, .or([p]), table: "refs")))
    }

    /// A unique declared index is not enforced: duplicates are accepted, and
    /// both are found.
    @Test func uniqueDeclaredIndexAcceptsDuplicates() async throws {
        let unique = IndexDeclaration(name: "ix_docs_source_u", table: "docs", columns: ["source_id"], unique: true)
        let storage = try await docsStore(indices: [unique])
        let (rows, visited) = try await queryVisits(storage, source("s1"))
        #expect(ids(rows) == ["d2", "d3"])
        #expect(visited == 2)
    }

    /// A partial index's predicate is ignored for indexing: every row is
    /// indexed, and the query's own predicate decides.
    @Test func partialDeclaredIndexMatchesTheScan() async throws {
        let partial = IndexDeclaration(
            name: "ix_docs_source_p", table: "docs", columns: ["source_id"],
            predicate: .eq(col("note"), .text("n1"))
        )
        let storage = try await docsStore(indices: [partial])
        let (rows, visited) = try await queryVisits(storage, source("s1"))
        #expect(ids(rows) == ["d2", "d3"], "the row outside the partial predicate is still found")
        #expect(visited == 2)
        #expect(rows == (try await queried(storage, .or([source("s1")]))))
    }

    /// A transaction that rewrites the indexed column and throws leaves the
    /// index as it was before.
    @Test func rollbackRestoresTheIndex() async throws {
        let storage = try await docsStore()
        struct TestError: Error {}
        await #expect(throws: TestError.self) {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.update(
                    table: "docs", values: ["source_id": .text("s9")], where: .eq(Column(table: "docs", name: "id"), .text("d2"))
                )
                throw TestError()
            }
        }
        let (old, oldVisited) = try await queryVisits(storage, source("s1"))
        #expect(ids(old) == ["d2", "d3"])
        #expect(oldVisited == 2)
        let (new, newVisited) = try await queryVisits(storage, source("s9"))
        #expect(new.isEmpty)
        #expect(newVisited == 0)
    }

    /// The dataset store records a unique dataset index as a unique constraint,
    /// which the index covers; a query on it returns what the scan returns.
    @Test func datasetQueryOnUniqueIndexColumnMatchesTheScan() async throws {
        let storage = makeStorage()
        let id = UUID()
        try await storage.datasetStore.createDataset(
            id: id,
            schema: DatasetSchema(columns: [.text("label"), .int("n")]),
            indexes: [DatasetIndexDeclaration(column: "label", unique: true)]
        )
        try await storage.datasetStore.appendRows(
            id: id, rows: (0..<8).map { ["label": .text("l\($0)"), "n": .int(Int64($0))] }
        )
        let p = StoragePredicate.eq(Column(table: "dataset", name: "label"), .text("l3"))
        let (rows, visited) = try await measuringVisits(storage) {
            try await storage.datasetStore.queryRows(id: id, predicate: p, orderBy: [], limit: nil, offset: nil, columns: nil)
        }
        let scanned = try await storage.datasetStore.queryRows(
            id: id, predicate: .or([p]), orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(rows.map(\.values) == [["label": .text("l3"), "n": .int(3)]])
        #expect(rows.map(\.values) == scanned.map(\.values))
        #expect(visited == 1, "a dataset query on a unique-indexed column should visit 1; visited \(visited)")
    }
}
