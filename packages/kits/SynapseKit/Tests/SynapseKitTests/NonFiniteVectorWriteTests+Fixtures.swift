// NonFiniteVectorWriteTests+Fixtures.swift
//
// The store, error and input helpers of NonFiniteVectorWriteTests (NonFiniteVectorWriteTests.swift).

import Testing
import EngramLib
import Foundation
import PersistenceKit
@testable import SynapseKit

extension NonFiniteVectorWriteTests {
    func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    /// True when `error` is `SynapseKitError.nonFiniteVector`, whatever its detail.
    func isNonFinite(_ error: any Error) -> Bool {
        if case .nonFiniteVector = error as? SynapseKitError { return true }
        return false
    }

    func floatInput(_ item: String, _ values: [Float], model: String = "f-m") -> VectorPayloadInput {
        VectorPayloadInput(itemID: item, vectorIndex: 0, payload: VectorPayload(floats: values),
                           modelID: model, modelVersion: "1", filedAt: now)
    }
}
