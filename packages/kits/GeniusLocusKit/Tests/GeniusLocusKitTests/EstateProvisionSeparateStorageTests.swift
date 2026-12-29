// EstateProvisionSeparateStorageTests.swift
// T12: provision and destroy with a separate corpus storage. Design notes are in
// EstateProvisionLifecycleTests.swift.

import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - T12: separate corpusStorage path

@Suite("EstateProvision — separate corpus storage", .scratchDirectory)
struct EstateProvisionSeparateStorageTests {

    @Test
    func provisionGLKWithSeparateCorpusStorageMountsBothStores() async throws {
        let kit = GeniusLocusKit()
        let primaryStorage = makeInMemoryStorage()
        let corpusStorage = makeInMemoryStorage()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(primaryStorage),
            storage: primaryStorage,
            corpusStorage: EstateBackingStorage(
                storage: corpusStorage, newDatabase: try await newEstateDatabase(corpusStorage)),
            owner: provisionTestOwner,
            params: glkParams(), now: fixedReferenceTime
        )

        // Both corpus and vector store must be wired.
        let corpus = await kit.corpusKits[handle]
        let vs = await kit.vectorStores[handle]
        #expect(corpus != nil, "separate corpusStorage path must wire a Corpus")
        #expect(vs != nil, "separate corpusStorage path must wire a VectorStore")

        let state = await kit.mountState(for: handle)
        #expect(state == .mounted)
    }

    @Test
    func destroyGLKWithSeparateStorageSucceeds() async throws {
        let kit = GeniusLocusKit()
        let primaryStorage = makeInMemoryStorage()
        let corpusStorage = makeInMemoryStorage()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(primaryStorage),
            storage: primaryStorage,
            corpusStorage: EstateBackingStorage(
                storage: corpusStorage, newDatabase: try await newEstateDatabase(corpusStorage)),
            owner: provisionTestOwner,
            params: glkParams(), now: fixedReferenceTime
        )

        // destroy must succeed and remove the estate from the registry.
        try await kit.destroy(
            storage: primaryStorage,
            corpusStorage: corpusStorage,
            handle: handle
        )
        let separateCount = await kit.openEstateCount
        #expect(separateCount == 0)
    }
}
