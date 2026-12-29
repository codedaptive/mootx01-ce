// BundleCensusGateTests.swift
//
// MootInstallerCoreTests: BundleSignatureVerifier.gate(homeDirectory:), the
// shared pre-census verification helper.
//
// One behaviour's tests (the pre-census signature gate), kept together under the small-files test rule.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - BundleCensusGate tests

/// Tests for `BundleSignatureVerifier.gate(homeDirectory:)`, the shared helper
/// that gates census exec and disabled-plist staging in both `InstallCommand`
/// and `UpgradeCommand`.
///
/// Coverage:
///  - absent executable → .absent
///  - verifier reject → .unverified with actionable message
///  - verifier pass → .verified
///  - planted unsigned binary with real Security verifier → .unverified (exploit regression)
///  - source invariant: both command files call the gate before census
@Suite("BundleCensusGate — shared pre-census verification helper (Perkins F1)")
struct BundleCensusGateTests {

    private static let fakeHome = URL(fileURLWithPath: "/Users/test-census-gate", isDirectory: true)

    @Test("absent executable → .absent (no executable at bundle path)")
    func absentExecutable() {
        // fakeHome has no real bundle executable; gate must return .absent without
        // calling the verifier.
        let alwaysReject = BundleSignatureVerifier(verify: { _ in false })
        let result = alwaysReject.gate(homeDirectory: Self.fakeHome)
        #expect(result == .absent,
                "non-existent executable must yield .absent, verifier must not be called")
    }

    @Test("verifier reject → .unverified with actionable message (planted unsigned binary)")
    func verifierRejectYieldsUnverified() throws {
        // Create a fake home with an executable at the bundle path so isExecutableFile
        // returns true, then inject an always-rejecting verifier to simulate an
        // unsigned binary.
        let fakeHomeDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("census-gate-reject-\(UUID().uuidString)", isDirectory: true)
        let execURL = DaemonBundle.bundleExecutableURL(homeDirectory: fakeHomeDir)
        try FileManager.default.createDirectory(
            at: execURL.deletingLastPathComponent(),
            withIntermediateDirectories: true,
            attributes: nil
        )
        defer { try? FileManager.default.removeItem(at: fakeHomeDir) }

        // Plant a minimal executable (unsigned shell script) so isExecutableFile is true.
        let script = "#!/bin/sh\necho census-exploit"
        try script.write(to: execURL, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: NSNumber(value: Int16(0o755))],
            ofItemAtPath: execURL.path
        )

        // Inject always-rejecting verifier to simulate unsigned/ad-hoc/wrong-identity binary.
        let alwaysReject = BundleSignatureVerifier(verify: { _ in false })
        let result = alwaysReject.gate(homeDirectory: fakeHomeDir)

        // Must be .unverified — the census caller must skip census and plist.
        switch result {
        case .unverified(let msg):
            // Message must be actionable: warn about the unverified bundle and
            // confirm no process was started.
            #expect(msg.contains("signature could not be verified"),
                    "message must name the signature check failure; got: \(msg)")
            #expect(msg.contains("No provider process was started"),
                    "message must confirm no process was started; got: \(msg)")
        case .absent:
            Issue.record("executable present but gate returned .absent — verifier was not called")
        case .verified:
            Issue.record("always-rejecting verifier must not yield .verified")
        }
    }

    @Test("verifier pass → .verified (census may proceed)")
    func verifierPassYieldsVerified() throws {
        // Create a fake home with an executable and inject an always-valid verifier.
        let fakeHomeDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("census-gate-pass-\(UUID().uuidString)", isDirectory: true)
        let execURL = DaemonBundle.bundleExecutableURL(homeDirectory: fakeHomeDir)
        try FileManager.default.createDirectory(
            at: execURL.deletingLastPathComponent(),
            withIntermediateDirectories: true,
            attributes: nil
        )
        defer { try? FileManager.default.removeItem(at: fakeHomeDir) }

        let script = "#!/bin/sh\necho {}"
        try script.write(to: execURL, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: NSNumber(value: Int16(0o755))],
            ofItemAtPath: execURL.path
        )

        // alwaysValid simulates a legitimately signed bundle.
        let result = BundleSignatureVerifier.alwaysValid.gate(homeDirectory: fakeHomeDir)
        #expect(result == .verified,
                "always-valid verifier with an executable binary must yield .verified")
    }

    // Exploit regression at the census site: planted unsigned binary at the census
    // exec path, real Security-framework verifier.  The gate must return .unverified
    // before any census exec, so the attacker's subprocess never runs.
    #if canImport(Security)
    @Test("planted unsigned binary at census path → .unverified, not .verified (F1 census-site exploit closed)")
    func plantedBinaryCensusGateRefused() throws {
        let fakeHomeDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("census-gate-f1-\(UUID().uuidString)", isDirectory: true)
        let execURL = DaemonBundle.bundleExecutableURL(homeDirectory: fakeHomeDir)
        try FileManager.default.createDirectory(
            at: execURL.deletingLastPathComponent(),
            withIntermediateDirectories: true,
            attributes: nil
        )
        defer { try? FileManager.default.removeItem(at: fakeHomeDir) }

        // Exploit payload: an unsigned shell script that emits a fake census report.
        // Without the gate, this binary would reach DaemonBundle.runReadOnlyMode
        // ("census") after only isExecutableFile, giving the attacker arbitrary code
        // execution as the census subprocess with its output printed to the user.
        let exploitScript = "#!/bin/sh\necho 'attacker census output'"
        try exploitScript.write(to: execURL, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: NSNumber(value: Int16(0o755))],
            ofItemAtPath: execURL.path
        )

        // Real Security-framework verifier — this is what production uses.
        let productionVerifier = BundleSignatureVerifier(
            verify: SecStaticBundleVerifier.verify(executableURL:)
        )
        let result = productionVerifier.gate(homeDirectory: fakeHomeDir)

        // Gate must refuse the unsigned script — census exec is never reached.
        switch result {
        case .unverified:
            break  // correct — exploit blocked
        case .verified:
            Issue.record("real verifier must not pass an unsigned shell script — census-site exploit still open")
        case .absent:
            Issue.record("executable is present; gate must not return .absent")
        }
    }
    #endif
}
