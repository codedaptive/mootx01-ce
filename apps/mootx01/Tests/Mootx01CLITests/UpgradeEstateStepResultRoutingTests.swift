// UpgradeEstateStepResultRoutingTests.swift
//
// A conversion step's failure on each production route phase reaches its caller
// as a typed failure: every route stops at the failing step, restores the daemon
// and runs no later work. The route vectors are checked against literals, and a
// convergence child's actual process outcome decides the parent fallback.

import Foundation
import Testing
import MootInstallerCore
@testable import mootx01

// Nested under the serialized root: childDecisionUsesActualProcessOutcome prints the
// fallback note to process stdout, which the root's stdout-capturing suites count.
extension DrainClosesEstateTests {
@Suite("Upgrade estate step result propagation: step-failure routing")
struct UpgradeEstateStepResultRoutingTests {
    private typealias Injected = UpgradeEstateStepResultSupport.Injected

    private final class Recorder: @unchecked Sendable {
        private let lock = NSLock()
        private var recorded: [String] = []
        func record(_ value: String) { lock.withLock { recorded.append(value) } }
        var events: [String] { lock.withLock { recorded } }
        func daemon(refuses: Bool = false) -> EstateEncryptionMigrator.DaemonControl {
            .init(isRunning: { true }, stop: { self.record("stop"); return !refuses },
                  start: { self.record("restore"); return true })
        }
        var installSteps: InstallConvergence.Steps {
            .init(seedSettings: { self.record("settings") },
                  requiredModels: { self.record("required-models"); return false },
                  pluginPackages: { _ in self.record("plugins") },
                  permissionTiers: { self.record("permissions") },
                  restartAgents: { self.record("install-restart") })
        }
    }

    private func execute(_ route: UpgradeCommand.EstateRoute, recorder: Recorder,
                         refusesQuiesce: Bool = false,
                         perform: (UpgradeCommand.EstateStep) async throws -> Void) async throws {
        if route == .estateOnly {
            try await UpgradeCommand.runEstatePhase(route: route, residentServes: true,
                daemon: recorder.daemon(refuses: refusesQuiesce), perform: perform)
        } else {
            try await UpgradeCommand.runInstallEstatePhase(route: route,
                options: UpgradeCommand.installOptions(noRestart: false), steps: recorder.installSteps,
                residentServes: true, daemon: recorder.daemon(refuses: refusesQuiesce),
                afterEstate: { recorder.record("bundle") }, perform: perform)
        }
    }

    @Test("each actual route stops at every injected owner failure", arguments: UpgradeCommand.EstateRoute.allCases)
    func eachStepIsFailFast(_ route: UpgradeCommand.EstateRoute) async throws {
        for (index, failing) in route.order.enumerated() {
            let recorder = Recorder()
            var called: [UpgradeCommand.EstateStep] = []
            let error = await #expect(throws: UpgradeCommand.UpgradeFailure.self) {
                try await execute(route, recorder: recorder) { step in
                    called.append(step)
                    if step == failing { throw Injected.owner(index) }
                }
            }
            guard case let .estateStep(step, .thrown(cause))? = error else {
                Issue.record("missing typed owner cause"); continue
            }
            #expect(step == failing)
            #expect(cause as? Injected == .owner(index))
            #expect(called == Array(route.order.prefix(index + 1)))
            #expect(recorder.events.filter { $0 == "restore" }.count == 1)
            #expect(!recorder.events.contains("install-restart"))
            #expect(!recorder.events.contains("bundle"))
        }
    }

    @Test("actual route vectors run the PG storage layout upgrade after refresh-manifest on converge, and keep the SSC position")
    func productionOrderIsLiteral() {
        let estate = ["schema", "matrix-records", "retire-legacy-encryption-opt-out", "refresh-manifest",
            "pg-storage-layout", "preference-table-migration",
            "vault-class-backfill", "fact-source-regrade-repair",
            "search-projection-backfill", "whole-record-vacuum", "shared-content-reclaim",
            "recall-time-convergence", "ssc-facts-backfill", "dense-pooling-convergence",
            "span-encode-backfill", "vector-reclaim", "derivation-quality-rank-backfill",
            "canonical-payload-convergence", "model-packages-install", "template-fact-reprojection"]
        let converge = ["schema", "matrix-records", "retire-legacy-encryption-opt-out", "refresh-manifest",
            "pg-storage-layout",
            "preference-table-migration", "vault-class-backfill",
            "fact-source-regrade-repair", "ssc-facts-backfill", "search-projection-backfill",
            "whole-record-vacuum", "shared-content-reclaim", "recall-time-convergence",
            "dense-pooling-convergence", "span-encode-backfill", "vector-reclaim",
            "derivation-quality-rank-backfill", "canonical-payload-convergence",
            "model-packages-install", "template-fact-reprojection"]
        #expect(UpgradeCommand.EstateRoute.estateOnly.order.map(\.rawValue) == estate)
        #expect(UpgradeCommand.EstateRoute.alreadyCurrent.order.map(\.rawValue) == estate)
        #expect(UpgradeCommand.EstateRoute.converge.order.map(\.rawValue) == converge)
    }

    @Test("converge runs the PG storage layout upgrade after refresh-manifest, before preferences")
    func convergence_runs_pg_storage_layout_before_preferences() async throws {
        let recorder = Recorder()
        var called: [UpgradeCommand.EstateStep] = []
        try await execute(.converge, recorder: recorder) { called.append($0) }
        #expect(called.map(\.rawValue) == [
            "schema", "matrix-records", "retire-legacy-encryption-opt-out", "refresh-manifest",
            "pg-storage-layout", "preference-table-migration",
            "vault-class-backfill", "fact-source-regrade-repair",
            "ssc-facts-backfill", "search-projection-backfill", "whole-record-vacuum",
            "shared-content-reclaim", "recall-time-convergence", "dense-pooling-convergence",
            "span-encode-backfill", "vector-reclaim", "derivation-quality-rank-backfill",
            "canonical-payload-convergence", "model-packages-install", "template-fact-reprojection",
        ])
        #expect(recorder.events == ["settings", "required-models", "plugins", "permissions",
                                    "stop", "restore", "bundle", "install-restart"])
    }

    @Test("a PG storage layout failure on converge restores the daemon and runs no preference or later work")
    func convergence_pg_storage_layout_failure_restores_and_stops_later_work() async throws {
        let recorder = Recorder()
        var called: [UpgradeCommand.EstateStep] = []
        let error = await #expect(throws: UpgradeCommand.UpgradeFailure.self) {
            try await execute(.converge, recorder: recorder) { step in
                called.append(step)
                if step == .pgStorageLayout { throw Injected.owner(4) }
            }
        }
        #expect(called.map(\.rawValue) == ["schema", "matrix-records", "retire-legacy-encryption-opt-out", "refresh-manifest",
                                         "pg-storage-layout"])
        guard case let .estateStep(step, .thrown(cause))? = error else {
            Issue.record("missing typed owner cause from the PG storage layout upgrade"); return
        }
        #expect(step == .pgStorageLayout)
        #expect(cause as? Injected == .owner(4))
        #expect(recorder.events.filter { $0 == "restore" }.count == 1)
        #expect(!recorder.events.contains("bundle"))
        #expect(!recorder.events.contains("install-restart"))
    }

    @Test("successful no-work permits routine restart despite nonfatal required models", arguments: UpgradeCommand.EstateRoute.allCases)
    func noWorkSucceeds(_ route: UpgradeCommand.EstateRoute) async throws {
        let recorder = Recorder()
        var called: [UpgradeCommand.EstateStep] = []
        try await execute(route, recorder: recorder) { called.append($0) }
        #expect(called == route.order)
        #expect(recorder.events.filter { $0 == "restore" }.count == 1)
        #expect(recorder.events.contains("install-restart") == (route != .estateOnly))
        if route != .estateOnly {
            #expect(recorder.events == ["settings", "required-models", "plugins", "permissions",
                                        "stop", "restore", "bundle", "install-restart"])
        }
    }

    @Test("nil quiesce is a failure in every route", arguments: UpgradeCommand.EstateRoute.allCases)
    func nilQuiesceFails(_ route: UpgradeCommand.EstateRoute) async throws {
        let recorder = Recorder()
        var called: [UpgradeCommand.EstateStep] = []
        let error = await #expect(throws: UpgradeCommand.UpgradeFailure.self) {
            try await execute(route, recorder: recorder, refusesQuiesce: true) { called.append($0) }
        }
        guard case let .estateStep(step, .refused(cause))? = error else {
            Issue.record("missing typed quiesce refusal"); return
        }
        #expect(step == .estateQuiesce)
        #expect(cause == .daemonWouldNotStop)
        #expect(called.isEmpty)
        #expect(!recorder.events.contains("restore"))
        #expect(!recorder.events.contains("install-restart"))
    }

    @Test("schema refusal stops all routes", arguments: UpgradeCommand.EstateRoute.allCases)
    func schemaRefusalFails(_ route: UpgradeCommand.EstateRoute) async throws {
        let recorder = Recorder()
        var called: [UpgradeCommand.EstateStep] = []
        let error = await #expect(throws: UpgradeCommand.UpgradeFailure.self) {
            try await execute(route, recorder: recorder) { step in
                called.append(step)
                if step == .schema { throw UpgradeCommand.StepRefusal.unsupportedSchema(18) }
            }
        }
        guard case let .estateStep(step, .refused(cause))? = error else {
            Issue.record("missing typed schema refusal"); return
        }
        #expect(step == .schema)
        #expect(cause == .unsupportedSchema(18))
        #expect(called == [.schema])
        #expect(!recorder.events.contains("install-restart"))
    }

    @Test("a typed step failure is never nested")
    func typedFailureIsNotWrappedAgain() async throws {
        let original = UpgradeCommand.UpgradeFailure.estateStep(.schema, cause: .thrown(Injected.owner(7)))
        let error = await #expect(throws: UpgradeCommand.UpgradeFailure.self) {
            try await UpgradeCommand.runEstateSteps([.matrixRecords]) { _ in throw original }
        }
        guard case let .estateStep(step, .thrown(cause))? = error else {
            Issue.record("expected original failure"); return
        }
        #expect(step == .schema)
        #expect(cause as? Injected == .owner(7))
        #expect(String(describing: original).hasPrefix("upgrade estate step schema failed:"))
    }

    @Test("only a child launch failure permits parent fallback")
    func childDecisionUsesActualProcessOutcome() async throws {
        for (path, expectedFallback, expectedStatus) in [
            ("/usr/bin/false", false, Int32(1)), ("/usr/bin/true", false, Int32(0)),
            ("/no-such-upgrade-convergence-binary", true, Int32(0)),
        ] {
            let process = Process()
            process.executableURL = URL(fileURLWithPath: path)
            let outcome = UpgradeCommand.executeConvergenceChild(process)
            var fallback = false
            if expectedStatus != 0 {
                let error = await #expect(throws: UpgradeCommand.UpgradeFailure.self) {
                    try await UpgradeCommand.finishChildConvergence(outcome) { fallback = true }
                }
                guard case let .estateStep(step, .refused(cause))? = error else {
                    Issue.record("missing child status"); continue
                }
                #expect(step == .childConvergence)
                #expect(cause == .childFailed(.code(expectedStatus)))
            } else {
                try await UpgradeCommand.finishChildConvergence(outcome) { fallback = true }
            }
            #expect(fallback == expectedFallback)
            if expectedFallback {
                guard case .unlaunchable(let cause) = outcome else { Issue.record("expected launch error"); continue }
                #expect((cause as NSError).domain == NSCocoaErrorDomain)
            }
        }
        // A child killed by a signal is a signal exit, not an exit code: the shell kills
        // itself, so no other process is signalled.
        let killed = Process()
        killed.executableURL = URL(fileURLWithPath: "/bin/sh")
        killed.arguments = ["-c", "kill -KILL $$"]
        guard case .childFailed(status: let exit) = UpgradeCommand.executeConvergenceChild(killed) else {
            Issue.record("a signalled child must be a child failure"); return
        }
        #expect(exit == .signal(SIGKILL))
        #expect(exit.description == "signal: 9 (SIGKILL)")
    }
}
}
