// UpgradeCommandSourceTests+InstallRoutine.swift
//
// Install and upgrade run the install routine, and only through it.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    /// `mootx01 install` runs the install routine after its depth pass and
    /// before the daemon registration, without the restart (the registration
    /// starts the services) and with the hosts it wired skipped.
    @Test("install runs the install routine after the depth pass, before the daemon registration, without a restart")
    func installRunsTheInstallRoutine() throws {
        let installURL = Self.commandSourceURL.deletingLastPathComponent().appendingPathComponent("InstallCommand.swift")
        let source = try String(contentsOf: installURL, encoding: .utf8)
        let depth = try #require(source.range(of: "print(\"Integration depth: ")?.lowerBound)
        let routine = try #require(source.range(of: "await InstallConvergence.run(")?.lowerBound)
        let daemon = try #require(source.range(of: "LaunchAgent.installDaemon(")?.lowerBound)
        #expect(depth < routine && routine < daemon)
        let call = source[routine..<daemon]
        #expect(call.contains("restartAgents: false"))
        #expect(call.contains("migratePermissions: !noPermissions"))
        #expect(call.contains("skipPluginHosts: Set(clients.filter { installed.contains($0.displayName) }"))
    }

    /// Every path that converges the machine runs the install routine: the
    /// shared `runConvergence` (the re-executed `--converge-only` pass and its
    /// fallback) and the up-to-date path. Nothing else in the command restarts
    /// the agents or rematerializes plugins on its own.
    @Test("upgrade's converging paths run the install routine, and only through it")
    func convergingPathsRunTheInstallRoutine() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        #expect(source.components(separatedBy: "InstallConvergence.run(").count - 1 == 1)
        #expect(source.components(separatedBy: "Self.runInstallEstatePhase(").count - 1 == 2)
        let convergence = try #require(source.range(of: "private func runConvergence(")?.lowerBound)
        let end = try #require(source.range(of: "private func convergeDaemonBundle", range: convergence..<source.endIndex)?.lowerBound)
        #expect(source[convergence..<end].contains("Self.runInstallEstatePhase("))
        #expect(source[convergence..<end].contains("route: .converge"))
        // The definition plus its two callers: --converge-only and the re-exec fallback.
        #expect(source.components(separatedBy: "runConvergence(").count - 1 == 3)
        #expect(!source.contains("LaunchAgent.restart("))
        #expect(!source.contains("func rematerializePluginDepth"))
    }
}
