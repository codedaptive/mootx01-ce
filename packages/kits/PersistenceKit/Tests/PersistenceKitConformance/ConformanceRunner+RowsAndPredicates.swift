// ConformanceRunner+RowsAndPredicates.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Row fixtures

    func rowFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        defer { Task { await storage.close() } }

        var items: [[String: TypedValue]] = []
        for i in 0..<10 {
            var row: [String: TypedValue] = [:]
            row["id"] = .uuid(UUID())
            row["flags"] = .bitmap(Int64(i) & 0x0F)
            row["name"] = .text("item-\(i)")
            row["count"] = .int(Int64(i * 10))
            row["created"] = .timestamp(Date(timeIntervalSince1970: TimeInterval(1_700_000_000 + i)))
            row["active"] = .bool(i % 2 == 0)
            row["score"] = .float(Double(i) * 1.5)
            items.append(row)
        }

        for item in items {
            let handle = try await storage.rowStore.insert(table: "items", values: item)
            // `testSchema`'s primary key column is "id" (not the "row_id"
            // fallback name). A backend that looks up a literal "row_id" mints a random
            // UUID for this table. Asserting the returned handle carries the real "id"
            // value, across every backend this runner exercises, guards against that.
            guard case .uuid(let realID) = item["id"] else {
                Issue.record("\(backendName): fixture row missing .uuid id value")
                continue
            }
            #expect(handle.key == realID, "\(backendName): insert must return the schema-declared PK value, not a random UUID")
        }

        let total = try await storage.rowStore.count(table: "items", where: nil)
        #expect(total == 10, "\(backendName): count after 10 inserts")

        let active = try await storage.rowStore.count(
            table: "items",
            where: .eq(Column(table: "items", name: "active"), .bool(true))
        )
        #expect(active == 5, "\(backendName): active=true count")

        let ordered = try await storage.rowStore.query(
            table: "items",
            where: nil,
            orderBy: [OrderClause(column: Column(table: "items", name: "count"), direction: .ascending)],
            limit: 3,
            offset: nil
        )
        #expect(ordered.count == 3, "\(backendName): limit honored")
        #expect(ordered[0]["count"] == .int(0), "\(backendName): ascending order")
        #expect(ordered[2]["count"] == .int(20), "\(backendName): ascending order tail")
    }

    // MARK: - Predicate fixtures

    func predicateFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        defer { Task { await storage.close() } }

        for bits: Int64 in [0x01, 0x03, 0x07, 0x0F, 0x10, 0x80] {
            _ = try await storage.rowStore.insert(
                table: "items",
                values: [
                    "id": .uuid(UUID()),
                    "flags": .bitmap(bits),
                    "name": .text("bits_\(bits)"),
                    "count": .int(bits),
                    "created": .timestamp(Date())
                ]
            )
        }

        let col = Column(table: "items", name: "flags")

        // bitmaskAll
        let allBit0 = try await storage.rowStore.count(table: "items", where: .bitmaskAll(col, mask: 0x01))
        #expect(allBit0 == 4, "\(backendName): bitmaskAll 0x01 → 0x01,0x03,0x07,0x0F")

        let allBit012 = try await storage.rowStore.count(table: "items", where: .bitmaskAll(col, mask: 0x07))
        #expect(allBit012 == 2, "\(backendName): bitmaskAll 0x07 → 0x07,0x0F")

        // bitmaskAny
        let anyBit47 = try await storage.rowStore.count(table: "items", where: .bitmaskAny(col, mask: 0x90))
        #expect(anyBit47 == 2, "\(backendName): bitmaskAny 0x90 → 0x10,0x80")

        // bitmaskNone
        let noneHighBits = try await storage.rowStore.count(table: "items", where: .bitmaskNone(col, mask: 0xF0))
        #expect(noneHighBits == 4, "\(backendName): bitmaskNone 0xF0 → 0x01,0x03,0x07,0x0F")

        // bitwiseEq
        let exactMatch = try await storage.rowStore.count(table: "items", where: .bitwiseEq(col, expected: 0x03, mask: 0x0F))
        #expect(exactMatch == 1, "\(backendName): bitwiseEq exact 0x03")

        // logical combinations
        let andCount = try await storage.rowStore.count(
            table: "items",
            where: .and([
                .bitmaskAll(col, mask: 0x01),
                .bitmaskNone(col, mask: 0xF0)
            ])
        )
        #expect(andCount == 4, "\(backendName): AND combination")

        let orCount = try await storage.rowStore.count(
            table: "items",
            where: .or([
                .eq(col, .bitmap(0x10)),
                .eq(col, .bitmap(0x80))
            ])
        )
        #expect(orCount == 2, "\(backendName): OR combination")

        let notCount = try await storage.rowStore.count(
            table: "items",
            where: .not(.bitmaskAll(col, mask: 0x01))
        )
        #expect(notCount == 2, "\(backendName): NOT combination")

        // comparison
        let countCol = Column(table: "items", name: "count")
        let gt = try await storage.rowStore.count(table: "items", where: .gt(countCol, .int(10)))
        #expect(gt == 3, "\(backendName): count > 10 → 0x0F=15, 0x10=16, 0x80=128")

        let inCount = try await storage.rowStore.count(
            table: "items",
            where: .in(col, [.bitmap(0x01), .bitmap(0x80)])
        )
        #expect(inCount == 2, "\(backendName): IN")
    }
}
