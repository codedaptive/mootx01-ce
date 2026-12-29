// ProbeIncompatibleTests.swift
//
// MootInstallerCoreTests: ProviderOwnershipProbe.detect's incompatible verdicts.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore
import ServingLib

// MARK: - Incompatible cases

@Suite("ProviderOwnershipProbe — incompatible")
struct ProbeIncompatibleTests {

    @Test("owner newer than CLI can understand → .incompatible(.updateApp)")
    func incompatibleNewer() {
        // The running owner's data-plane revision is newer than what this CLI
        // supports.  Surface the verdict verbatim.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.updateApp.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .updateApp))
    }

    @Test("owner's CLI service is too old for this client → .incompatible(.updateCliService)")
    func incompatibleCliService() {
        // The running provider (the CLI service) is older than the revision this
        // CLI binary requires.  Surface verbatim.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.updateCliService.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .updateCliService))
    }

    @Test("CLI client too old for the running owner → .incompatible(.updateCliClient)")
    func incompatibleCliClient() {
        // This CLI binary is older than the revision the running owner requires
        // for its clients.  Surface verbatim.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.updateCliClient.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .updateCliClient))
    }

    @Test("generation downgrade → .incompatible(.generationDowngrade)")
    func incompatibleGenerationDowngrade() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.generationDowngrade.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .generationDowngrade))
    }

    @Test("incompatible with unknown verdict → .unauthenticated (fail-closed)")
    func incompatibleUnknownVerdict() {
        // An unrecognised verdict string cannot be decoded — fail-closed so the
        // caller does not proceed with install when the owner's status is unclear.
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": "future-unknown-verdict",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }

    @Test("incompatible with missing verdict field → .unauthenticated (fail-closed)")
    func incompatibleMissingVerdict() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .unauthenticated)
    }
}
