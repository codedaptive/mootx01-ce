// ConformanceRunner+Blob.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Blob fixtures

    func blobFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        defer { Task { await storage.close() } }

        let payload = Data([0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE, 0xBA, 0xBE])
        try await storage.blobStore.put(key: "test/binary", bytes: payload)

        let retrieved = try await storage.blobStore.get(key: "test/binary")
        #expect(retrieved == payload, "\(backendName): blob round-trip preserves bytes")

        let exists = try await storage.blobStore.exists(key: "test/binary")
        #expect(exists, "\(backendName): blob exists after put")

        let size = try await storage.blobStore.size(key: "test/binary")
        #expect(size == 8, "\(backendName): blob size matches payload")

        try await storage.blobStore.delete(key: "test/binary")
        let afterDelete = try await storage.blobStore.exists(key: "test/binary")
        #expect(!afterDelete, "\(backendName): blob gone after delete")

        let missing = try await storage.blobStore.get(key: "nonexistent")
        #expect(missing == nil, "\(backendName): missing blob returns nil")
    }
}
