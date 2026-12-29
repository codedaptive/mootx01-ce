import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension DerivationSyncStorageForwardingTests {
    @Test("countGrouped forwards the base's grouped rows")
    func countGroupedForwardsTheBasesGroupedRows() async throws {
        let schema = SchemaDeclaration(kitID: "derivation-sync-storage-count-grouped", version: 1, tables: [
            TableDeclaration(
                name: "grouped_items",
                columns: [
                    ColumnDeclaration(name: "id", type: .text, nullable: false),
                    ColumnDeclaration(name: "parent", type: .text, nullable: true)
                ],
                primaryKey: ["id"]
            )
        ])
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: schema)
        let rows = base.rowStore
        for (id, parent) in [
            ("1", TypedValue.text("ABC")),
            ("2", TypedValue.text("abc")),
            ("3", TypedValue.text("abd")),
            ("4", TypedValue.null),
            ("5", TypedValue.text("B"))
        ] {
            try await rows.insert(table: "grouped_items", values: [
                "id": .text(id),
                "parent": parent
            ])
        }
        let wrapper = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let grouped = try await wrapper.rowStore.countGrouped(
            table: "grouped_items",
            groupBy: .asciiLowercased("parent"),
            where: .lt(Column(table: "grouped_items", name: "id"), .text("5"))
        )
        #expect(grouped == [
            RowGroupCount(key: nil, count: 1),
            RowGroupCount(key: "abc", count: 2),
            RowGroupCount(key: "abd", count: 1)
        ])
    }
}
