// ErasureLedgerTests.swift
//
// Tests for the erasure ledger.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

struct ErasureLedgerTests {

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
    }

    func ledgerSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "ErasureLedgerTestKit",
            version: 1,
            tables: [
                ErasureLedgerSchema.ledgerTable,
            ]
        )
    }

    struct SpellingCase: Sendable {
        let records: [(String, HLC)]
        let lookup: String
        let expectedId: String?
        let expectedHlc: HLC?
    }

    @Test(arguments: [
        SpellingCase(
            records: [("3F2504E0-4F89-11D3-9A0C-0305E82C3301", HLC(physicalTime: 1000, logicalCount: 1, nodeID: 0))],
            lookup: "3f2504e0-4f89-11d3-9a0c-0305e82c3301",
            expectedId: "3F2504E0-4F89-11D3-9A0C-0305E82C3301",
            expectedHlc: HLC(physicalTime: 1000, logicalCount: 1, nodeID: 0)
        ),
        SpellingCase(
            records: [("3f2504e0-4f89-11d3-9a0c-0305e82c3301", HLC(physicalTime: 2000, logicalCount: 1, nodeID: 0))],
            lookup: "3F2504E0-4F89-11D3-9A0C-0305E82C3301",
            expectedId: "3f2504e0-4f89-11d3-9a0c-0305e82c3301",
            expectedHlc: HLC(physicalTime: 2000, logicalCount: 1, nodeID: 0)
        ),
        SpellingCase(
            records: [("drawer-x", HLC(physicalTime: 3000, logicalCount: 1, nodeID: 0))],
            lookup: "DRAWER-X", expectedId: nil, expectedHlc: nil
        ),
        SpellingCase(
            records: [
                ("3F2504E0-4F89-11D3-9A0C-0305E82C3301", HLC(physicalTime: 4000, logicalCount: 1, nodeID: 0)),
                ("3f2504e0-4f89-11d3-9a0c-0305e82c3301", HLC(physicalTime: 5000, logicalCount: 1, nodeID: 0)),
            ],
            lookup: "3f2504e0-4f89-11d3-9a0c-0305e82c3301",
            expectedId: "3f2504e0-4f89-11d3-9a0c-0305e82c3301",
            expectedHlc: HLC(physicalTime: 5000, logicalCount: 1, nodeID: 0)
        ),
        SpellingCase(
            records: [
                ("3f2504e0-4f89-11d3-9a0c-0305e82c3301", HLC(physicalTime: 5000, logicalCount: 1, nodeID: 0)),
                ("3F2504E0-4F89-11D3-9A0C-0305E82C3301", HLC(physicalTime: 4000, logicalCount: 1, nodeID: 0)),
            ],
            lookup: "3F2504E0-4F89-11D3-9A0C-0305E82C3301",
            expectedId: "3F2504E0-4F89-11D3-9A0C-0305E82C3301",
            expectedHlc: HLC(physicalTime: 4000, logicalCount: 1, nodeID: 0)
        ),
        SpellingCase(
            records: [
                ("3f2504e0-4f89-11d3-9a0c-0305e82c3301", HLC(physicalTime: 5000, logicalCount: 1, nodeID: 0)),
                ("3F2504E0-4F89-11D3-9A0C-0305E82C3301", HLC(physicalTime: 4000, logicalCount: 1, nodeID: 0)),
            ],
            lookup: "3f2504e0-4F89-11d3-9A0C-0305e82c3301",
            expectedId: "3F2504E0-4F89-11D3-9A0C-0305E82C3301",
            expectedHlc: HLC(physicalTime: 4000, logicalCount: 1, nodeID: 0)
        ),
    ])
    func uuidSpellingLookup(_ testCase: SpellingCase) async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())
        for (id, hlc) in testCase.records {
            try await ErasureLedgerOps.recordErasure(rowStore: storage.rowStore, drawerId: id, erasedHlc: hlc)
        }
        let erased = try await ErasureLedgerOps.isErased(rowStore: storage.rowStore, drawerId: testCase.lookup)
        let entry = try await ErasureLedgerOps.lookupErasure(rowStore: storage.rowStore, drawerId: testCase.lookup)
        #expect(erased == (testCase.expectedId != nil))
        #expect(entry?.drawerId == testCase.expectedId)
        #expect(entry?.erasedHlc == testCase.expectedHlc)
    }

    @Test func recordAndLookupErasure() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        let hlc = HLC(physicalTime: 5_000, logicalCount: 1, nodeID: 0)

        try await ErasureLedgerOps.recordErasure(
            rowStore: storage.rowStore,
            drawerId: "drawer-42",
            erasedHlc: hlc
        )

        let entry = try await ErasureLedgerOps.lookupErasure(
            rowStore: storage.rowStore,
            drawerId: "drawer-42"
        )
        #expect(entry != nil)
        #expect(entry?.drawerId == "drawer-42")
        #expect(entry?.erasedHlc == hlc)
    }

    @Test func isErasedReturnsTrueForRecordedId() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        try await ErasureLedgerOps.recordErasure(
            rowStore: storage.rowStore,
            drawerId: "erased-1",
            erasedHlc: HLC(physicalTime: 1_000, logicalCount: 1, nodeID: 0)
        )

        let result = try await ErasureLedgerOps.isErased(
            rowStore: storage.rowStore,
            drawerId: "erased-1"
        )
        #expect(result == true)
    }

    @Test func isErasedReturnsFalseForUnrecordedId() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        let result = try await ErasureLedgerOps.isErased(
            rowStore: storage.rowStore,
            drawerId: "never-erased"
        )
        #expect(result == false)
    }

    @Test func lookupNonexistentReturnsNil() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        let entry = try await ErasureLedgerOps.lookupErasure(
            rowStore: storage.rowStore,
            drawerId: "ghost"
        )
        #expect(entry == nil)
    }

    @Test func updateRejectedOnAppendOnlyTable() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        try await ErasureLedgerOps.recordErasure(
            rowStore: storage.rowStore,
            drawerId: "d1",
            erasedHlc: HLC(physicalTime: 1_000, logicalCount: 1, nodeID: 0)
        )

        // Attempting to update should throw appendOnlyViolation.
        await #expect(throws: StorageError.self) {
            _ = try await storage.rowStore.update(
                table: ErasureLedgerTables.ledger,
                values: ["erased_hlc": .hlc(HLC(physicalTime: 9_999, logicalCount: 1, nodeID: 0))],
                where: .eq(
                    Column(table: ErasureLedgerTables.ledger, name: "drawer_id"),
                    .text("d1")
                )
            )
        }
    }

    @Test func deleteRejectedOnAppendOnlyTable() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        try await ErasureLedgerOps.recordErasure(
            rowStore: storage.rowStore,
            drawerId: "d2",
            erasedHlc: HLC(physicalTime: 2_000, logicalCount: 1, nodeID: 0)
        )

        // Attempting to delete should throw appendOnlyViolation.
        await #expect(throws: StorageError.self) {
            _ = try await storage.rowStore.delete(
                table: ErasureLedgerTables.ledger,
                where: .eq(
                    Column(table: ErasureLedgerTables.ledger, name: "drawer_id"),
                    .text("d2")
                )
            )
        }
    }

    @Test func multipleErasuresCoexist() async throws {
        let storage = makeStorage()
        try await storage.open(schema: ledgerSchema())

        for i in 1...5 {
            try await ErasureLedgerOps.recordErasure(
                rowStore: storage.rowStore,
                drawerId: "drawer-\(i)",
                erasedHlc: HLC(physicalTime: Int64(i * 1000), logicalCount: 1, nodeID: 0)
            )
        }

        // All five should be findable.
        for i in 1...5 {
            let found = try await ErasureLedgerOps.isErased(
                rowStore: storage.rowStore,
                drawerId: "drawer-\(i)"
            )
            #expect(found == true)
        }

        // Non-existent still returns false.
        let notFound = try await ErasureLedgerOps.isErased(
            rowStore: storage.rowStore,
            drawerId: "drawer-99"
        )
        #expect(notFound == false)
    }
}
