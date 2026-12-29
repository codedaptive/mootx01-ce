// ConformanceRunner+GeneratedColumns.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Generated column fixtures

    func generatedColumnFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.generatedSchema)
        defer { Task { await storage.close() } }

        // 0xA5 = 1010_0101: low=0x5, high=0xA, bit7 set.
        let idA = UUID()
        _ = try await storage.rowStore.insert(
            table: "gen_items",
            values: ["id": .uuid(idA), "flags": .bitmap(0xA5), "name": .text("a")]
        )
        // 0x42 = 0100_0010: low=0x2, high=0x4, bit7 clear.
        let idB = UUID()
        _ = try await storage.rowStore.insert(
            table: "gen_items",
            values: ["id": .uuid(idB), "flags": .bitmap(0x42), "name": .text("b")]
        )

        let rowsA = try await storage.rowStore.query(
            table: "gen_items",
            where: .eq(Column(table: "gen_items", name: "id"), .uuid(idA))
        )
        #expect(rowsA.count == 1, "\(backendName): generated row A present")
        #expect(rowsA[0]["low_nibble"] == .int(0x5),
                "\(backendName): low_nibble of 0xA5")
        #expect(rowsA[0]["high_nibble"] == .int(0xA),
                "\(backendName): high_nibble of 0xA5")
        #expect(rowsA[0]["has_bit7"] == .bool(true),
                "\(backendName): has_bit7 of 0xA5")

        let rowsB = try await storage.rowStore.query(
            table: "gen_items",
            where: .eq(Column(table: "gen_items", name: "id"), .uuid(idB))
        )
        #expect(rowsB[0]["low_nibble"] == .int(0x2),
                "\(backendName): low_nibble of 0x42")
        #expect(rowsB[0]["has_bit7"] == .bool(false),
                "\(backendName): has_bit7 of 0x42")

        // The generated column is filterable like any other column.
        let lowIsFive = try await storage.rowStore.count(
            table: "gen_items",
            where: .eq(Column(table: "gen_items", name: "low_nibble"), .int(0x5))
        )
        #expect(lowIsFive == 1, "\(backendName): filter on generated column")

        // Updating the source column recomputes the generated value.
        _ = try await storage.rowStore.update(
            table: "gen_items",
            values: ["flags": .bitmap(0x0F)],
            where: .eq(Column(table: "gen_items", name: "id"), .uuid(idB))
        )
        let rowsBUpdated = try await storage.rowStore.query(
            table: "gen_items",
            where: .eq(Column(table: "gen_items", name: "id"), .uuid(idB))
        )
        #expect(rowsBUpdated[0]["low_nibble"] == .int(0xF),
                "\(backendName): generated value recomputed on update")
        #expect(rowsBUpdated[0]["has_bit7"] == .bool(false),
                "\(backendName): bit7 still clear after update to 0x0F")
    }
}
