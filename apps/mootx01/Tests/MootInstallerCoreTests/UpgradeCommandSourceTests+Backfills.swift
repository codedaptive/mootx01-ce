// UpgradeCommandSourceTests+Backfills.swift
//
// The --backfill-only flag and branch, and the already-current route's backfills.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    @Test("--backfill-only flag is declared in UpgradeCommand")
    func backfillOnlyFlagDeclared() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        // The property wrapper and the flag name must both be present.
        #expect(source.contains("backfill-only"))
        #expect(source.contains("backfillOnly"))
    }

    @Test("--backfill-only branch calls only the estate data steps, gates them on the schema step, and exits non-zero on failure")
    func backfillOnlyBranchIsHeadless() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        // The estate-only branch must select the tested production route phase.
        let branchStart = try #require(
            source.range(of: "if estateOnly {")?.lowerBound)
        let branchEnd = try #require(
            source.range(of: "return\n        }\n\n        // --check:", range: branchStart..<source.endIndex)?.upperBound)
        let branch = source[branchStart..<branchEnd]
        // Behavioral UpgradeEstateStepResultRoutingTests prove every route vector,
        // fail-fast cause propagation and restart suppression. Pin the CLI's
        // binding to that phase here, rather than a duplicate inline sequence.
        #expect(branch.contains("try await Self.runEstatePhase("))
        #expect(branch.contains("route: .estateOnly"))
        #expect(branch.contains("ResidentDaemonQuiesce.residentServes(pidURL: estate.pidURL)"))
        // The schema step runs only from the route order (schema first, see
        // `everyRouteBeginsWithSchemaMatrixRetireRefresh`), never inline here.
        #expect(!branch.contains("runSchemaUpgrade("), "the schema step runs from the route order only")
        // Retired steps must not come back.
        #expect(!branch.contains("runAdornmentStoreMigration"))
        #expect(!branch.contains("runDistilledRepresentationConvergence"))
        // A throwing phase leaves the caller's typed error intact; the CLI's
        // outer error boundary is responsible for the nonzero exit.
        #expect(!branch.contains("catch"))
        // launchd and network calls must NOT appear in the branch.
        #expect(!branch.contains("convergeDaemonBundle"))
        // No install routine: no required-model fetch, no plugin convergence, no restart.
        #expect(!branch.contains("InstallConvergence"))
        #expect(!branch.contains("offerEstateEncryptionIfNeeded"))
        #expect(!branch.contains("download"))
    }

    @Test("An already-current upgrade still runs the KG fact backfill")
    func currentVersionRunsKGFactBackfill() throws {
        let commandURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // MootInstallerCoreTests
            .deletingLastPathComponent()   // Tests
            .deletingLastPathComponent()   // apps/mootx01
            .appendingPathComponent("Sources/mootx01/Commands/UpgradeCommand.swift")
        let source = try String(contentsOf: commandURL, encoding: .utf8)

        let currentBranch = try #require(
            source.range(of: "guard let tag else {")?.lowerBound)
        let branchReturn = try #require(
            source.range(
                of: "\n                return",
                range: currentBranch..<source.endIndex)?.upperBound)
        let branch = source[currentBranch..<branchReturn]

        #expect(branch.contains("route: .alreadyCurrent"))
        // The production install phase carries plugins and restart after the estate steps.
        #expect(branch.contains("Self.runInstallEstatePhase("))
        #expect(branch.contains("Self.installOptions(noRestart: noRestart)"))
        #expect(branch.contains("offerEstateEncryptionIfNeeded(estate: estate, home: home, now: now)"))
    }
}
