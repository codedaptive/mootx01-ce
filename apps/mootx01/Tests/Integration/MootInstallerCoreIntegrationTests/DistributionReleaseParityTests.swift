// DistributionReleaseParityTests.swift
//
// The release workflow spells the daemon artifact as DaemonBundle does. It
// reads .github/workflows/release.yml, a real repository file, so it is an
// integration test, skipped by the unit run.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Distribution parity — release workflow")
struct DistributionReleaseParityTests {

    /// Repo root, located from this file's path:
    /// apps/mootx01/Tests/Integration/MootInstallerCoreIntegrationTests/DistributionReleaseParityTests.swift.
    private var repoRoot: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()  // MootInstallerCoreIntegrationTests
            .deletingLastPathComponent()  // Integration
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

    @Test("release.yml builds and stages the same artifact spellings")
    func releaseParity() throws {
        let workflow = try contents(".github/workflows/release.yml")
        #expect(workflow.contains("mootx01-daemon"))
        #expect(workflow.contains(DaemonBundle.bundleName))
    }
}
