// EstateManifestPolicyStoreTests.swift
//
// Manifest-backed daemon persistence: the policy stores persist dreaming and
// maintenance policy, bandit, and daemon cycle state THROUGH the public substrate
// interface (`kit.meta(in:key:)` reads, `kit.setMeta(in:key:value:)` writes). These
// tests prove the store's own encoding round-trips over an in-memory manifest; the
// dreaming daemon-state round-trip through a live estate is in
// Tests/Integration/NeuronKitIntegrationTests/EstateManifestPolicyStoreTests.swift.
// Cross-restart durability of the underlying manifest table is proven separately by
// LocusKit's EstateTests reopen test.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import SubstrateTypes
@testable import NeuronKit

/// An in-memory estate manifest: one string value per key, absent until set.
private actor FakeManifest {
    private var values: [String: String] = [:]

    func meta(_ key: String) -> String? { values[key] }

    func setMeta(_ key: String, _ value: String) { values[key] = value }
}

@Suite("EstateManifestPolicyStore — manifest-backed daemon persistence")
struct EstateManifestPolicyStoreTests {

    /// A dreaming store over a fresh in-memory manifest.
    private func fakeDreamingStore() -> EstateManifestDreamingPolicyStore {
        let manifest = FakeManifest()
        return EstateManifestDreamingPolicyStore(
            meta: { key in await manifest.meta(key) },
            setMeta: { key, value in await manifest.setMeta(key, value) })
    }

    /// A maintenance store over a fresh in-memory manifest.
    private func fakeMaintenanceStore() -> EstateManifestMaintenancePolicyStore {
        let manifest = FakeManifest()
        return EstateManifestMaintenancePolicyStore(
            meta: { key in await manifest.meta(key) },
            setMeta: { key, value in await manifest.setMeta(key, value) })
    }

    // MARK: - Dreaming

    @Test("Dreaming policy round-trips through the estate manifest")
    func dreamingPolicyRoundTrip() async throws {
        let store = fakeDreamingStore()

        // Absent before first save.
        #expect(try await store.loadPolicy() == nil)

        let policy = DreamingPolicy(
            minSuccessRate: 0.55, minConfidence: 0.8, minAttempts: 5,
            tickIntervalMs: 45_000, eventObservationThreshold: 2)
        try await store.savePolicy(policy)
        #expect(try await store.loadPolicy() == policy)
    }

    @Test("Dreaming bandit round-trips through the estate manifest")
    func dreamingBanditRoundTrip() async throws {
        let store = fakeDreamingStore()

        #expect(try await store.loadBandit() == nil)

        var bandit = SolverBandit()
        bandit.observe(arm: .timer, reward: 1.0)
        bandit.observe(arm: .event, reward: 0.0)
        try await store.saveBandit(bandit)
        #expect(try await store.loadBandit() == bandit)
    }

    // MARK: - Maintenance

    @Test("Maintenance policy round-trips through the estate manifest")
    func maintenancePolicyRoundTrip() async throws {
        let store = fakeMaintenanceStore()

        #expect(try await store.loadPolicy() == nil)

        let policy = MaintenancePolicy()
        try await store.savePolicy(policy)
        #expect(try await store.loadPolicy() == policy)
    }

    @Test("Maintenance daemon state round-trips through the estate manifest")
    func maintenanceDaemonStateRoundTrip() async throws {
        let store = fakeMaintenanceStore()

        #expect(try await store.loadDaemonState() == nil)

        let state = MaintenanceDaemonState(
            lastTickAt: Date(timeIntervalSince1970: 1_700_000_500),
            lastAuditCheckAt: Date(timeIntervalSince1970: 1_700_000_400),
            proposedKeys: ["decay:room-1", "tombstone:row-9"],
            cycleCount: 3)
        try await store.saveDaemonState(state)
        #expect(try await store.loadDaemonState() == state)
    }
}
