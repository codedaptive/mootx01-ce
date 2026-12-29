// SpanVectorStoreTests+Fixtures.swift
//
// The store and span helpers of SpanVectorStoreTests (SpanVectorStoreTests.swift).

import Testing
import EngramLib
import Foundation
import PersistenceKit
@testable import SynapseKit

extension SpanVectorStoreTests {
    func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    func span(_ index: UInt32, _ bytes: [Int8], scale: Float, start: Int, end: Int) -> SpanVectorInput {
        SpanVectorInput(index: index, int8: bytes, scale: scale, startWord: start, endWord: end,
                        contentVersion: "cv-\(index)")
    }
}
