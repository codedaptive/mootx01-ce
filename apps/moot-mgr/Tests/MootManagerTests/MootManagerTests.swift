// MootManagerTests.swift
//
// Focused manager tests that open no store and touch no directory: the CLI
// parser and the not-started error handling. The end-to-end pipeline and the tests
// on a started manager's store are in the integration target's MootManagerTests.swift
// and the suite files beside it, and config resolution against a scratch config
// directory in its ManagerConfigTests.swift.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Monitoring switch

struct MootManagerMonitoringTests {

    @Test("Operations before start() throw ManagerError.notStarted")
    func notStartedThrows() async throws {
        let manager = MootManager(config: ManagerConfig(storeURL: managerTempStoreURL()))
        await #expect(throws: ManagerError.notStarted) {
            try await manager.isMonitoring()
        }
        await #expect(throws: ManagerError.notStarted) {
            try await manager.setMonitoring(true)
        }
        await #expect(throws: ManagerError.notStarted) {
            _ = try await manager.runRetention(now: Date())
        }
    }
}

// MARK: - CLI parsing

struct ManagerCLITests {

    @Test("parse maps the command surface correctly")
    func parseCommands() {
        let cases: [(args: [String], expected: ManagerCommand?)] = [
            ([], ManagerCommand.help),
            (["help"], ManagerCommand.help),
            (["--help"], ManagerCommand.help),
            (["status"], ManagerCommand.status),
            (["serve"], ManagerCommand.serve),
            (["monitoring", "on"], ManagerCommand.monitoringOn),
            (["monitoring", "off"], ManagerCommand.monitoringOff),
            (["monitoring", "status"], ManagerCommand.monitoringStatus),
            (["retention", "run"], ManagerCommand.retentionRun),
        ]
        for c in cases {
            #expect(ManagerCLI.parse(c.args) == c.expected, "args: \(c.args)")
        }
    }

    @Test("parse rejects malformed commands")
    func parseRejects() {
        #expect(ManagerCLI.parse(["monitoring"]) == nil)
        #expect(ManagerCLI.parse(["monitoring", "bogus"]) == nil)
        #expect(ManagerCLI.parse(["retention"]) == nil)
        #expect(ManagerCLI.parse(["retention", "bogus"]) == nil)
        #expect(ManagerCLI.parse(["nonsense"]) == nil)
    }
}
