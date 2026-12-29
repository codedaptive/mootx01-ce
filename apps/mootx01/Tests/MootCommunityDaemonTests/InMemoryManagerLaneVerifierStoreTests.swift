import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite struct InMemoryManagerLaneVerifierStoreTests {
    @Test func emptyStoreLoadsNil() async throws {
        let store = InMemoryManagerLaneVerifierStore()
        #expect(try await store.load() == nil)
    }

    @Test func savedVerifierLoads() async throws {
        let store = InMemoryManagerLaneVerifierStore()
        let verifier = ManagerLaneVerifier(algorithm: "scram-sha-256", iterations: 600_000,
            salt: Data([1]), storedKey: Data([2]), serverKey: Data([3]))
        try await store.save(verifier)
        #expect(try await store.load() == verifier)
    }

    @Test func secondSaveReplacesFirst() async throws {
        let store = InMemoryManagerLaneVerifierStore()
        try await store.save(ManagerLaneVerifier(algorithm: "scram-sha-256", iterations: 600_000,
            salt: Data([1]), storedKey: Data([2]), serverKey: Data([3])))
        let replacement = ManagerLaneVerifier(algorithm: "scram-sha-256", iterations: 600_000,
            salt: Data([4]), storedKey: Data([5]), serverKey: Data([6]))
        try await store.save(replacement)
        #expect(try await store.load() == replacement)
    }
}
