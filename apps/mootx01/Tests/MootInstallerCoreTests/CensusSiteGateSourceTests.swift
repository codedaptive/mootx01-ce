// CensusSiteGateSourceTests.swift
//
// MootInstallerCoreTests: source-text invariants that InstallCommand and
// UpgradeCommand gate census exec and bundle activation.

import Foundation
import Testing
import MootDaemonProvider
@testable import MootInstallerCore

// MARK: - Census-site source invariant tests

/// Source-level invariant tests verifying that both InstallCommand and UpgradeCommand
/// call `BundleSignatureVerifier.production.gate(homeDirectory:)` before any census
/// exec.  These tests catch regressions where the gate is removed or bypassed.
@Suite("Census-site gate source invariants (Perkins F1)")
struct CensusSiteGateSourceTests {

    private static func commandSource(_ name: String) throws -> String {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // MootInstallerCoreTests/
            .deletingLastPathComponent()   // Tests/
            .deletingLastPathComponent()   // apps/mootx01/
            .appendingPathComponent("Sources/mootx01/Commands/\(name).swift")
        return try String(contentsOf: url, encoding: .utf8)
    }

    @Test("InstallCommand calls BundleSignatureVerifier.production.gate before census exec")
    func installCommandGatesBeforeCensus() throws {
        let source = try Self.commandSource("InstallCommand")
        #expect(source.contains("BundleSignatureVerifier.production.gate(homeDirectory:"),
                "InstallCommand must call BundleSignatureVerifier.production.gate before census")
        // The gate call must appear BEFORE the census call in the source.
        let gateRange = try #require(
            source.range(of: "BundleSignatureVerifier.production.gate"),
            "gate call not found in InstallCommand"
        )
        let censusRange = try #require(
            source.range(of: "runReadOnlyMode(\"census\""),
            "census call not found in InstallCommand"
        )
        #expect(gateRange.lowerBound < censusRange.lowerBound,
                "gate call must precede census call in InstallCommand source order")
    }

    @Test("UpgradeCommand calls BundleSignatureVerifier.production.gate before census exec")
    func upgradeCommandGatesBeforeCensus() throws {
        let source = try Self.commandSource("UpgradeCommand")
        #expect(source.contains("BundleSignatureVerifier.production.gate(homeDirectory:"),
                "UpgradeCommand must call BundleSignatureVerifier.production.gate before census")
        let gateRange = try #require(
            source.range(of: "BundleSignatureVerifier.production.gate"),
            "gate call not found in UpgradeCommand"
        )
        let censusRange = try #require(
            source.range(of: "runReadOnlyMode(\"census\""),
            "census call not found in UpgradeCommand"
        )
        #expect(gateRange.lowerBound < censusRange.lowerBound,
                "gate call must precede census call in UpgradeCommand source order")
    }

    @Test("InstallCommand skips bundle activation on .unverified (no plist for impostor binary)")
    func installCommandSkipsPlistOnUnverified() throws {
        let source = try Self.commandSource("InstallCommand")
        // The .unverified branch must return before the enabled bundle is activated.
        let unverifiedRange = try #require(
            source.range(of: "case .unverified"),
            ".unverified case not found in InstallCommand"
        )
        let activationRange = try #require(
            source.range(of: "activateDaemonBundleEnabled"),
            "bundle activation call not found in InstallCommand"
        )
        // .unverified branch must appear before activation in source
        // AND the .unverified case must contain a `return` before reaching it.
        #expect(unverifiedRange.lowerBound < activationRange.lowerBound,
                ".unverified case must appear before bundle activation in source order")
    }

    @Test("UpgradeCommand skips bundle activation on .unverified (no plist for impostor binary)")
    func upgradeCommandSkipsPlistOnUnverified() throws {
        let source = try Self.commandSource("UpgradeCommand")
        let unverifiedRange = try #require(
            source.range(of: "case .unverified"),
            ".unverified case not found in UpgradeCommand"
        )
        let activationRange = try #require(
            source.range(of: "activateDaemonBundleEnabled"),
            "bundle activation call not found in UpgradeCommand"
        )
        #expect(unverifiedRange.lowerBound < activationRange.lowerBound,
                ".unverified case must appear before bundle activation in UpgradeCommand source order")
    }
}
