// LANDiscoveryVisibilityPolicyTests.swift — ConvergenceKitFederationTests
//
// LANDiscovery visibility policy. Deterministic; no live-network activity.
// FakeLANDiscoverySession is injected so NWBrowser/NWListener are never started.
//
// Test coverage:
//   T-3: Visibility policy defaults to .off; setVisibility round-trips correctly.

import Testing
import Foundation
@testable import ConvergenceKitFederation

// MARK: - T-3: Visibility policy

@Suite("LANDiscovery — DiscoveryVisibilityPolicy")
struct LANDiscoveryVisibilityPolicyTests {

    @Test("default visibility is .off when no key is stored")
    func defaultVisibilityIsOff() {
        let suite = "test.vis.default.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        defer { d.removePersistentDomain(forName: suite) }
        #expect(DiscoveryVisibilityPolicy.visibility(defaults: d) == .off)
    }

    @Test("visibility-off default means callers must not call startDiscovery")
    func visibilityOffSuppressesDiscovery() throws {
        // LANDiscovery does not read UserDefaults itself — the caller (Federation
        // panel / app layer) reads the policy and conditionally calls startDiscovery.
        // This test verifies that pattern: when visibility is .off, startDiscovery
        // is not called, and the session records zero advertise/browse starts.
        let suite = "test.vis.off.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        defer { d.removePersistentDomain(forName: suite) }

        let visibility = DiscoveryVisibilityPolicy.visibility(defaults: d)
        #expect(visibility == .off)

        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(publicKey: makeTestPublicKey(), displayName: "Test", session: fake)

        // Simulate the caller respecting the off policy.
        if visibility != .off {
            try discovery.startDiscovery()
        }

        #expect(fake.advertiseCallCount == 0, "advertise must not start when caller respects off policy")
        #expect(fake.browseCallCount == 0, "browse must not start when caller respects off policy")
        #expect(discovery.discoveredPeersArray.isEmpty)
    }

    @Test("setVisibility / visibility round-trips all three values")
    func visibilityRoundTrip() {
        let suite = "test.vis.rt.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        defer { d.removePersistentDomain(forName: suite) }

        for v in DiscoveryVisibility.allCases {
            DiscoveryVisibilityPolicy.setVisibility(v, defaults: d)
            #expect(DiscoveryVisibilityPolicy.visibility(defaults: d) == v)
        }
    }
}
