// DistributionParityTests.swift
//
// Distribution parity for the daemon bundle (MACD-2c2): build-pkg.sh and the
// Makefile spell the DaemonBundle constants (DaemonBundleContractTests.swift
// describes the contract). Reads repository files located from #filePath, so
// this file stays directly in MootInstallerCoreTests.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Distribution parity — one constant surface, two spellings (MACD-2c2)")
struct DistributionParityTests {

    /// Repo root, located from this file's path:
    /// apps/mootx01/Tests/MootInstallerCoreTests/DistributionParityTests.swift.
    private var repoRoot: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()  // MootInstallerCoreTests
            .deletingLastPathComponent()  // Tests
            .deletingLastPathComponent()  // mootx01
            .deletingLastPathComponent()  // apps
            .deletingLastPathComponent()  // repo root
    }

    private func contents(_ relativePath: String) throws -> String {
        try String(
            contentsOf: repoRoot.appendingPathComponent(relativePath), encoding: .utf8
        )
    }

    @Test("build-pkg.sh stages the daemon bundle under the constant's name")
    func buildPkgParity() throws {
        let script = try contents("distribution/macos/build-pkg.sh")
        #expect(script.contains(DaemonBundle.bundleName))
        #expect(script.contains(DaemonBundle.executableName))
    }

    @Test("the Makefile pkg recipe builds and passes the daemon shell artifact")
    func makefileParity() throws {
        let makefile = try contents("Makefile")
        #expect(makefile.contains("mootx01-daemon"))
        #expect(makefile.contains(DaemonBundle.bundleName))
    }
}
