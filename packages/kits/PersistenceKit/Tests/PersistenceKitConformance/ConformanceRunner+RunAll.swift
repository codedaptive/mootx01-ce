// ConformanceRunner+RunAll.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Fixture groups

    public func runAll() async throws {
        try await schemaFixtures()
        try await multiKitSchemaFixtures()
        try await freshOpenAddColumnIdempotentFixtures()
        try await freshOpenDropColumnIdempotentFixtures()
        try await nineOperationLadderFixtures()
        try await shortLadderStampFixtures()
        try await multiKitReadFixtures()
        try await rowFixtures()
        try await predicateFixtures()
        try await likeFixtures()
        try await blobFixtures()
        try await vectorFixtures()
        try await auditFixtures()
        try await transactionFixtures()
        try await generatedColumnFixtures()
        try await appendOnlyFixtures()
        try await noKeyColumnUpdateAndDeleteFixtures()
        try await undeclaredRowIdUpdateAndDeleteFixture()
    }

    // MARK: - Schema fixtures

    func schemaFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        let version = try await storage.currentSchemaVersion()
        #expect(version == 1, "\(backendName): schema version after open")
        await storage.close()
    }
}
