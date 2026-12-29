// ContainerVectorWriteTests+Fixtures.swift
//
// The store and found-row helpers of ContainerVectorWriteTests (ContainerVectorWriteTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
import Synchronization
import Testing
@testable import SynapseKit

extension ContainerVectorWriteTests {
    func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    /// The node ids `nearestContainers` finds under `revisions`.
    func found(_ store: VectorStore, _ generation: Int64, _ revisions: [String: String]) async throws -> Set<String> {
        Set(try await store.nearestContainers(queryVector: [1, 0], spanModelID: "span-m", spanGeneration: generation,
                                               admittedRevisions: revisions, limit: 10).map(\.nodeID))
    }
}
