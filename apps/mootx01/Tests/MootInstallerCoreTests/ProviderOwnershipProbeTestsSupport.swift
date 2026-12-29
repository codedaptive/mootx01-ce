// ProviderOwnershipProbeTestsSupport.swift
// MootInstallerCoreTests — probe decode logic
//
// The fake home and fake subprocess helpers shared by the ProviderOwnershipProbe suites
// (ProbeAbsentTests, ProbeHealthyTests, ProbeUnauthenticatedTests,
// ProbeIncompatibleTests, ProbeFailClosedTests,
// ProbeMissingVerdictDecodeTests, ProbeSignatureVerifierTests).
// AppFirstInstallOrderTests and ProbeCoexistenceIntegrationTests also call
// probe(returning:) and fakeResult(json:), with their own fakeHome members.
//
// Tests the JSON-decoding logic of ProviderOwnershipProbe.detect via the
// internal test initialiser that injects a deterministic fake subprocess
// runner.  No real bundle binary is required; the decode path is exercised
// in isolation.
//
// Coverage:
//   1. Authenticated healthy bundled owner
//   2. Absent — binary not found (code -1)
//   3. Absent — shell mode not recognised (code 64) — distinguished from unauthenticated
//   4. Unauthenticated impostor — wrong MAC / crafted descriptor
//   5. Legacy schema-2 descriptor — classified unauthenticated, no kill
//   6. Incompatible newer — updateApp verdict
//   7. Incompatible older — updateCliService verdict
//   8. Incompatible CLI too old — updateCliClient verdict
//   9. Absent — descriptor file absent (outcome="absent" from subprocess)
//  10. Malformed JSON — fail-closed → unauthenticated
//  11. Unknown outcome string — fail-closed → unauthenticated
//  12. Healthy with no preference written (preferredKind absent from JSON)
//  13. Healthy with preference for bundled kind

import Foundation
@testable import MootInstallerCore

/// The home directory the seven suites listed above pass to detect; nothing exists under it.
let fakeHome = URL(fileURLWithPath: "/Users/test-probe", isDirectory: true)

// MARK: - Fake subprocess helpers

/// Build a fake subprocess result that returns the given JSON dictionary.
func fakeResult(code: Int32 = 0, json: [String: Any]) -> (code: Int32, output: String?) {
    let data = try? JSONSerialization.data(withJSONObject: json, options: [.sortedKeys])
    let string = data.flatMap { String(data: $0, encoding: .utf8) }
    return (code, string)
}

/// A probe with an injected runner that returns a fixed result.
func probe(returning result: (code: Int32, output: String?)) -> ProviderOwnershipProbe {
    ProviderOwnershipProbe(runner: { _, _ in result })
}
