// P02RepresentationTests+Fixtures.swift
//
// The vector, storage and hex helpers of P02RepresentationTests (P02RepresentationTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import SynapseKit

extension P02RepresentationTests {
    func expanded(_ prefix: [Float], _ dimensions: Int) -> [Float] {
        prefix + Array(repeating: 0, count: dimensions - prefix.count)
    }

    func storage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    func hexBytes(_ hex: String) -> [UInt8] {
        let digits = Array(hex.utf8)
        return stride(from: 0, to: digits.count, by: 2).map { UInt8(String(decoding: digits[$0..<$0 + 2], as: UTF8.self), radix: 16)! }
    }
}
