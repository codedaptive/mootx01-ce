// ProbeHealthyTests.swift
//
// MootInstallerCoreTests: ProviderOwnershipProbe.detect's healthy outcomes.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Healthy cases

@Suite("ProviderOwnershipProbe — healthy")
struct ProbeHealthyTests {

    @Test("authenticated healthy bundled owner → .healthy(.bundled, preferredKind)")
    func healthyBundledOwnerWithPreference() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "healthy",
            "kind": ProviderKind.bundled.rawValue,
            "preferredKind": ProviderKind.bundled.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .healthy(kind: .bundled, preferredKind: .bundled))
    }

    @Test("healthy bundled owner with no preference written → .healthy(.bundled, nil)")
    func healthyBundledOwnerNoPreference() {
        // preferredKind omitted from JSON when no preference file has been written yet.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "healthy",
            "kind": ProviderKind.bundled.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .healthy(kind: .bundled, preferredKind: nil))
    }

    @Test("healthy direct owner with bundled preference → .healthy(.direct, .bundled)")
    func healthyDirectOwnerWithBundledPreference() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "healthy",
            "kind": ProviderKind.direct.rawValue,
            "preferredKind": ProviderKind.bundled.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .healthy(kind: .direct, preferredKind: .bundled))
    }

    @Test("healthy report with unknown kind → .unauthenticated (fail-closed)")
    func healthyUnknownKind() {
        // An unrecognised kind string cannot be decoded into ProviderKind — fail-closed.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "healthy",
            "kind": "not-a-valid-kind",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("healthy report missing kind field → .unauthenticated (fail-closed)")
    func healthyMissingKind() {
        // A healthy report without kind is malformed — fail-closed.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "healthy",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }
}
