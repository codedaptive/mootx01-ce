// EstateDestroyTests.swift
// T8–T9: destroy for GLK and locus-only estates, and after a manual close. Design
// notes are in EstateProvisionLifecycleTests.swift.

import Testing
import GeniusLocusKitTestSupport
import GeniusLocusKit

// MARK: - T8–T9: destroy

@Suite("EstateProvision — destroy", .scratchDirectory)
struct EstateDestroyTests {

    @Test
    func destroyGLKClosesEstateAndClearsRegistry() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = glkParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: provisionTestOwner, params: params, now: fixedReferenceTime
        )
        // Verify it's open.
        let beforeCount = await kit.openEstateCount
        #expect(beforeCount == 1)

        try await kit.destroy(storage: storage, handle: handle)

        // Registry entry must be gone.
        let afterCount = await kit.openEstateCount
        #expect(afterCount == 0, "destroy must remove the estate from the registry")
        // Mount state for the handle must be nil (cleaned up).
        let state = await kit.mountState(for: handle)
        #expect(state == nil, "destroy must clear mount state")
    }

    @Test
    func destroyLocusOnlySucceedsWithoutSubStores() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: provisionTestOwner, params: locusOnlyParams(), now: fixedReferenceTime
        )
        // Must not throw — no sub-store teardown code paths needed.
        try await kit.destroy(storage: storage, handle: handle)

        let count = await kit.openEstateCount
        #expect(count == 0)
    }

    @Test
    func destroyAfterManualCloseStillSucceeds() async throws {
        // If the caller already closed the estate, destroy must not crash.
        // It falls through to sub-store teardown (registry entry already gone).
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = corpusOnlyParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: provisionTestOwner, params: params, now: fixedReferenceTime
        )
        // Manual close first.
        try await kit.close(handle)
        // destroy on a closed handle — must succeed.
        try await kit.destroy(storage: storage, handle: handle)
        // Nothing left in the registry.
        let count = await kit.openEstateCount
        #expect(count == 0)
    }
}
