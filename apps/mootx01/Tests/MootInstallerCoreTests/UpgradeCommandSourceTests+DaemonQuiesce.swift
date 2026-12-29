// UpgradeCommandSourceTests+DaemonQuiesce.swift
//
// Every estate step quiesces the resident daemon through ResidentDaemonQuiesce.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    @Test("Each backfill function routes its daemon quiesce through ResidentDaemonQuiesce")
    func backfillFunctionsQuiesceThroughTheSharedHelper() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)

        let steps: [(name: String, start: String, end: String)] = [
            ("runSchemaUpgrade",
             "private func runSchemaUpgrade",
             "private func runDensePoolingConvergence"),
            ("runDensePoolingConvergence",
             "private func runDensePoolingConvergence",
             "static func staleFormatBasisProviders"),
            ("runSpanEncodeBackfill",
             "private func runSpanEncodeBackfill",
             "static let retiredDenseFamilyModelIDs"),
            ("runVectorReclaim",
             "private func runVectorReclaim",
             "private func runSharedContentReclaimIfPending"),
            ("runSharedContentReclaimIfPending",
             "private func runSharedContentReclaimIfPending",
             "private func offerEstateEncryptionIfNeeded"),
        ]
        for step in steps {
            let start = try #require(source.range(of: step.start)?.lowerBound)
            let end = try #require(
                source.range(of: step.end, range: start..<source.endIndex)?.lowerBound)
            let body = source[start..<end]
            #expect(body.contains("Self.quiesceEstate("),
                    "\(step.name) must route its quiesce through the shared helper")
            #expect(body.contains("estatePIDURL: estate.pidURL,"),
                    "\(step.name) must decide the quiesce from the estate's own PID marker")
            #expect(body.contains("daemon: .launchd(homeDirectory: home)"),
                    "\(step.name) must hand the helper the launchd seam")
            #expect(!body.contains("LaunchAgent.isDaemonRunning"),
                    "\(step.name) must not query launchd on its own")
            #expect(!body.contains("LaunchAgent.stopDaemon"),
                    "\(step.name) must not stop the daemon on its own")
            #expect(!body.contains("LaunchAgent.startDaemon"),
                    "\(step.name) must not start the daemon on its own")
        }
        #expect(!source.contains("LaunchAgent.stopDaemon"))
        #expect(!source.contains("LaunchAgent.startDaemon"))
    }

    @Test("The encryption migration selects the launchd seam only for the resident estate")
    func encryptionMigrationSelectsDaemonControlByPredicate() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let start = try #require(
            source.range(of: "private func runEstateEncryptionMigration")?.lowerBound)
        let end = try #require(
            source.range(of: "/// Refresh the Claude Code plugin cache", range: start..<source.endIndex)?.lowerBound)
        let body = source[start..<end]
        #expect(body.contains("ResidentDaemonQuiesce.residentServes(pidURL: estate.pidURL)"))
        #expect(body.contains("daemon: resident ? .launchd(homeDirectory: home) : .none"))
    }
}
