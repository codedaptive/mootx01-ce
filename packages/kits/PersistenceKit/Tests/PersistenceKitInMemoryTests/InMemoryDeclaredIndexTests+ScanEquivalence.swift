// InMemoryDeclaredIndexTests+ScanEquivalence.swift
//
// InMemoryDeclaredIndexTests: the shapes that still scan, and equivalence of each
// indexed shape with the scan. The harness is in
// Support/DeclaredIndexScanHarnessFixtures.swift; the suite and its fixtures are
// in InMemoryDeclaredIndexTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryDeclaredIndexTests {

    // MARK: - Shapes that still scan

    @Test(arguments: [
        "or", "not", "neq", "lt", "eqInt", "eqNull", "like",
    ])
    func unindexedShapeVisitsEveryRow(_ shape: String) async throws {
        let predicate: StoragePredicate
        switch shape {
        case "or": predicate = .or([source("s1")])
        case "not": predicate = .not(source("s1"))
        case "neq": predicate = .neq(col("source_id"), .text("s1"))
        case "lt": predicate = .lt(col("source_id"), .text("s2"))
        case "eqInt": predicate = .eq(col("n"), .int(3))
        case "eqNull": predicate = .eq(col("source_id"), .null)
        default: predicate = .like(col("source_id"), "s1%")
        }
        let storage = try await docsStore()
        let (_, visited) = try await queryVisits(storage, predicate)
        #expect(visited == 8, "\(shape) should scan all 8 rows; visited \(visited)")
    }

    // MARK: - Equivalence with the scan

    @Test func indexedQueriesAndCountsMatchTheScan() async throws {
        let storage = try await docsStore()
        let byID = [OrderClause(column: col("id"))]
        for (label, p) in indexedShapes {
            let indexed = try await queried(storage, p)
            let scanned = try await queried(storage, .or([p]))
            #expect(indexed == scanned, "\(label): query rows differ from the scan")

            let indexedPage = try await storage.rowStore.query(table: "docs", where: p, orderBy: byID, limit: 1, offset: 1)
            let scannedPage = try await storage.rowStore.query(table: "docs", where: .or([p]), orderBy: byID, limit: 1, offset: 1)
            #expect(indexedPage.map(\.values) == scannedPage.map(\.values), "\(label): ordered page differs from the scan")

            let indexedCount = try await storage.rowStore.count(table: "docs", where: p)
            let scannedCount = try await storage.rowStore.count(table: "docs", where: .or([p]))
            #expect(indexedCount == scannedCount, "\(label): count \(indexedCount), scan \(scannedCount)")
        }
    }

    @Test func indexedUpdatesAndDeletesMatchTheScan() async throws {
        for (label, p) in indexedShapes {
            let updatedIndexed = try await writeOutcome { s in
                try await s.rowStore.update(table: "docs", values: ["note": .text("u")], where: p)
            }
            let updatedScanned = try await writeOutcome { s in
                try await s.rowStore.update(table: "docs", values: ["note": .text("u")], where: .or([p]))
            }
            #expect(updatedIndexed == updatedScanned, "\(label): update differs from the scan")

            let deletedIndexed = try await writeOutcome { s in
                try await s.rowStore.delete(table: "docs", where: p)
            }
            let deletedScanned = try await writeOutcome { s in
                try await s.rowStore.delete(table: "docs", where: .or([p]))
            }
            #expect(deletedIndexed == deletedScanned, "\(label): delete differs from the scan")
        }
    }
}
