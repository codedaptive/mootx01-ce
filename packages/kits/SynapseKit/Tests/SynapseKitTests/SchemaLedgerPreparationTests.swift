import Testing
@testable import SynapseKit

@Suite("SchemaLedgerPreparation")
struct SchemaLedgerPreparationTests {
    // MARK: §1 Constants

    @Test
    func constantsPinTheRenamePair() {
        #expect(VectorStore.kitID == "SynapseKit")
        #expect(VectorStore.schemaDeclaration.kitID == VectorStore.kitID)
        #expect(VectorStore.formerKitIDs == ["VectorKit"])
        #expect(VectorRepresentationClaims.kitID == "SynapseKitClaims")
        #expect(VectorRepresentationClaims.schemaDeclaration.kitID == VectorRepresentationClaims.kitID)
        #expect(VectorRepresentationClaims.formerKitIDs == ["VectorKitClaims"])
    }

    // MARK: §2 Fresh storage

    @Test
    func freshStorageIsANoOp() async throws {
        let storage = inMemory()
        try await VectorStore.prepareSchemaLedger(storage: storage)
        try await VectorRepresentationClaims.prepareSchemaLedger(storage: storage)
        #expect(try await version(storage, VectorStore.kitID) == 0)
        #expect(try await version(storage, "VectorKit") == 0)
        #expect(try await version(storage, VectorRepresentationClaims.kitID) == 0)
        #expect(try await version(storage, "VectorKitClaims") == 0)
    }

    // MARK: §3 Legacy rows move

    @Test
    func legacyRowsMoveToTheCurrentIds() async throws {
        let storage = inMemory()
        try await seedLedger(storage, kitID: "VectorKit", version: 6)
        try await seedLedger(storage, kitID: "VectorKitClaims", version: 1)

        try await VectorStore.prepareSchemaLedger(storage: storage)
        try await VectorRepresentationClaims.prepareSchemaLedger(storage: storage)

        #expect(try await version(storage, VectorStore.kitID) == 6)
        #expect(try await version(storage, "VectorKit") == 0)
        #expect(try await version(storage, VectorRepresentationClaims.kitID) == 1)
        #expect(try await version(storage, "VectorKitClaims") == 0)

        // A second call finds nothing to move and changes nothing.
        try await VectorStore.prepareSchemaLedger(storage: storage)
        #expect(try await version(storage, VectorStore.kitID) == 6)
    }

    @Test
    func rowsUnderBothIdsWarnAndAreLeftInPlace() async throws {
        let storage = inMemory()
        try await seedLedger(storage, kitID: "VectorKitClaims", version: 1)
        try await seedLedger(storage, kitID: VectorRepresentationClaims.kitID, version: 1)
        try await VectorRepresentationClaims.prepareSchemaLedger(storage: storage)
        #expect(try await version(storage, "VectorKitClaims") == 1)
        #expect(try await version(storage, VectorRepresentationClaims.kitID) == 1)
    }
}
