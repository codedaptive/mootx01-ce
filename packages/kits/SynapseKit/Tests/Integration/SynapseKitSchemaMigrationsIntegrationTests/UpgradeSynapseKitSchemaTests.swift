import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import SynapseKitSchemaMigrations
import Testing

struct UpgradeSynapseKitSchemaTests {
    @Test func olderStoreIsRefusedOnOpen() async throws {
        try await expectFrozenRefusal(seedKitID: "SynapseKit", storedVersion: 6)
    }

    @Test func formerIdStoreIsRefusedOnOpen() async throws {
        try await expectFrozenRefusal(seedKitID: "VectorKit", storedVersion: 0)
    }

    @Test func newerStoreIsRefusedWithSchemaMismatch() async throws {
        let estate = try UpgradeEstate()
        defer { estate.remove() }
        let storage = try await estate.seed(kitID: "SynapseKit", version: 8)
        await #expect(throws: SynapseKitError.schemaStoreFailed(.schemaMismatch(expected: 7, actual: 8))) {
            _ = try await upgradeSynapseKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission())
        }
        #expect(try await ledger(storage) == [
            "SynapseKit": 8, "VectorKit": 0, "SynapseKitClaims": 1, "VectorKitClaims": 0])
        try await expectGenerationThree(storage)
        await storage.close()
    }

    @Test(arguments: ["VectorKit", "SynapseKit"])
    func upgradePreservesGeneration(kitID: String) async throws {
        let estate = try UpgradeEstate()
        defer { estate.remove() }
        let storage = try await estate.seed(kitID: kitID, version: 6)
        #expect(try await hasGenerationIndex(storage) == false)
        let report = try await upgradeSynapseKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report == SynapseKitSchemaUpgradeReport(
            vectorStore: .init(kitID: "SynapseKit", storedVersion: 6, reachedVersion: 7),
            claims: .init(kitID: "SynapseKitClaims", storedVersion: 1, reachedVersion: 1)))
        #expect(try await ledger(storage) == [
            "SynapseKit": 7, "VectorKit": 0, "SynapseKitClaims": 1, "VectorKitClaims": 0])
        try await expectGenerationThree(storage)
        #expect(try await hasGenerationIndex(storage))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        await storage.close()
    }

    @Test func conflictingRowsStayInPlace() async throws {
        let estate = try UpgradeEstate()
        defer { estate.remove() }
        let storage = try await estate.seed(kitID: "VectorKit", version: 7)
        try await storage.open(schema: SchemaDeclaration(kitID: "SynapseKit", version: 7, tables: []))
        let report = try await upgradeSynapseKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.vectorStore == .init(kitID: "SynapseKit", storedVersion: 7, reachedVersion: 7))
        #expect(try await ledger(storage) == [
            "SynapseKit": 7, "VectorKit": 7, "SynapseKitClaims": 1, "VectorKitClaims": 0])
        try await expectGenerationThree(storage)
        await storage.close()
    }

    @Test func missingAdmissionLeavesFormerRowsUntouched() async throws {
        let estate = try UpgradeEstate()
        defer { estate.remove() }
        let storage = try await estate.seed(kitID: "VectorKit", version: 6)
        await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            _ = try await upgradeSynapseKitSchema(storage: storage, admission: nil)
        }
        #expect(try await ledger(storage) == [
            "SynapseKit": 0, "VectorKit": 6, "SynapseKitClaims": 0, "VectorKitClaims": 1])
        #expect(try await hasGenerationIndex(storage) == false)
        try await expectGenerationThree(storage)
        await storage.close()
    }

    @Test func currentStoreRunsNoDDL() async throws {
        let estate = try UpgradeEstate()
        defer { estate.remove() }
        let storage = try SQLiteStorage(configuration: estate.configuration)
        try await storage.open(schema: VectorStore.schemaDeclaration)
        try await storage.open(schema: VectorRepresentationClaims.schemaDeclaration)
        try await storage.withIndicesDropped([generationIndex]) {
            let report = try await upgradeSynapseKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission())
            #expect(report == SynapseKitSchemaUpgradeReport(
                vectorStore: .init(kitID: "SynapseKit", storedVersion: 7, reachedVersion: 7),
                claims: .init(kitID: "SynapseKitClaims", storedVersion: 1, reachedVersion: 1)))
            #expect(try await hasGenerationIndex(storage) == false)
        }
        #expect(try await ledger(storage) == [
            "SynapseKit": 7, "VectorKit": 0, "SynapseKitClaims": 1, "VectorKitClaims": 0])
        try await storage.open(schema: VectorStore.schemaDeclaration)
        await storage.close()
    }

    @Test func missingDeclarationsStayAbsent() async throws {
        let estate = try UpgradeEstate()
        defer { estate.remove() }
        let storage = try SQLiteStorage(configuration: estate.configuration)
        try await storage.open(schema: SchemaDeclaration(kitID: "OtherKit", version: 1, tables: []))
        let report = try await upgradeSynapseKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report == SynapseKitSchemaUpgradeReport(
            vectorStore: .init(kitID: "SynapseKit", storedVersion: 0, reachedVersion: 0),
            claims: .init(kitID: "SynapseKitClaims", storedVersion: 0, reachedVersion: 0)))
        #expect(try await storage.tableExists("vectors") == false)
        #expect(try await storage.tableExists("vector_rep_claims") == false)
        await storage.close()
    }
}
