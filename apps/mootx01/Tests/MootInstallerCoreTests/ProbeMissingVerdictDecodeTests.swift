// ProbeMissingVerdictDecodeTests.swift
//
// MootInstallerCoreTests: the incompatible-verdict decode paths
// (repairOwnership, keepOwnerNoOverlap, candidateCannotReadEstate).

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore
import ServingLib

// MARK: - Missing decode-path tests

@Suite("ProviderOwnershipProbe — incompatible decode paths (repairOwnership / keepOwnerNoOverlap / candidateCannotReadEstate)")
struct ProbeMissingVerdictDecodeTests {

    // These three VersionCompatibilityVerdict rawValues are covered here
    // in the JSON-decode path.  A typo in any rawValue would silently produce
    // .unauthenticated without any test catching the decode failure.

    @Test("repairOwnership verdict → .incompatible(.repairOwnership)")
    func incompatibleRepairOwnership() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.repairOwnership.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .repairOwnership))
    }

    @Test("keepOwnerNoOverlap verdict → .incompatible(.keepOwnerNoOverlap)")
    func incompatibleKeepOwnerNoOverlap() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.keepOwnerNoOverlap.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .keepOwnerNoOverlap))
    }

    @Test("candidateCannotReadEstate verdict → .incompatible(.candidateCannotReadEstate)")
    func incompatibleCandidateCannotReadEstate() {
        let p = probe(returning: fakeResult(json: [
            "mode": "owner-status",
            "outcome": "incompatible",
            "kind": ProviderKind.bundled.rawValue,
            "verdict": VersionCompatibilityVerdict.candidateCannotReadEstate.rawValue,
        ]))
        #expect(p.detect(homeDirectory: fakeHome) == .incompatible(verdict: .candidateCannotReadEstate))
    }
}
