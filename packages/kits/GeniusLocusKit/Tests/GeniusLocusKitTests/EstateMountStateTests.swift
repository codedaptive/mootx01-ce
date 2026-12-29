// EstateMountStateTests.swift
// T5–T7: mount state transitions (mounted, quiesce, drain, close). Design notes are
// in EstateProvisionLifecycleTests.swift.

import Testing
import GeniusLocusKitTestSupport
import GeniusLocusKit

// MARK: - T5–T7: Mount state transitions

@Suite("EstateProvision — mount state transitions", .scratchDirectory)
struct EstateMountStateTests {

    @Test
    func freshlyProvisionedEstateIsMounted() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime
        )
        let state = await kit.mountState(for: handle)
        #expect(state == .mounted)
    }

    @Test
    func quiesceTransitionsMountedToQuiesced() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime
        )
        try await kit.quiesce(handle)
        let state = await kit.mountState(for: handle)
        #expect(state == .quiesced)
    }

    @Test
    func quiesceIsIdempotentOnAlreadyQuiescedEstate() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime
        )
        // Quiesce twice — must not throw on the second call.
        try await kit.quiesce(handle)
        try await kit.quiesce(handle) // idempotent
        let state = await kit.mountState(for: handle)
        #expect(state == .quiesced)
    }

    @Test
    func drainTransitionsToQuiesced() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime
        )
        try await kit.drain(handle)
        let state = await kit.mountState(for: handle)
        #expect(state == .quiesced,
            "drain must complete by transitioning to .quiesced")
    }

    @Test
    func mountStateForClosedHandleIsNil() async throws {
        // Open, close, then check mount state — must be nil after close.
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime
        )
        try await kit.close(handle)
        let state = await kit.mountState(for: handle)
        #expect(state == nil, "closed handle must return nil mount state")
    }
}
