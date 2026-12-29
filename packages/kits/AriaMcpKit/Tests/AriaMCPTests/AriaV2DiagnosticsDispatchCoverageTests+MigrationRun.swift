// AriaV2DiagnosticsDispatchCoverageTests+MigrationRun.swift: moot_migration_run dispatch: catalog
// wiring, the active-branch cap with and without discards, and the empty plan.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

extension AriaV2DiagnosticsDispatchCoverageTests {

    // MARK: - moot_migration_run

    /// Proves the moot_migration_run dispatch route is wired through the v2
    /// catalog.  The tool name in structuredContent must match the operation name
    /// regardless of whether the migration itself succeeds or returns a refusal.
    ///
    @Test("moot_migration_run dispatch path is wired through the v2 catalog")
    func migrationRunDispatchIsWiredThroughV2Catalog() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        do {
            let result = try await dispatcher.dispatch(name: "moot_migration_run", arguments: .object([
                "corpusName": .string("coverage-corpus"),
                "entries": .array([
                    .object(["id": .string("e1"), "content": .string("migration coverage entry")]),
                ]),
                "plans": .array([
                    .object([
                        "name": .string("plan-a"),
                        "room": .string("Testing"),
                        "latticeCode": .string("000"),
                        "embeddingModelID": .string("test-model-v1"),
                    ]),
                ]),
            ]))
            // The tool name in the envelope identifies the exact operation.
            // A stub for a different handler or a methodNotFound stub would
            // carry a different (or absent) tool name.
            let tool = result.objectValue?["structuredContent"]?.objectValue?["tool"]?.stringValue
            #expect(tool == "moot_migration_run")
            // When the operation succeeds, winner_branch_id must be present.
            if result.objectValue?["isError"] == .bool(false) {
                #expect(data(result)?["winner_branch_id"]?.stringValue != nil)
            }
            // A structured refusal (isError == true) is also acceptable; it still
            // proves the route reached the orchestration handler.
        } catch let rpcError as JSONRPCError {
            // A domain-level JSONRPCError means the handler was reached.
            // methodNotFound would indicate the route is NOT wired.
            #expect(rpcError.code != JSONRPCErrorCode.methodNotFound)
        }
    }

    /// V-c (dispatch): the estate holds at most 64 active branches. A no-winner
    /// run keeps every plan's branch active, because disqualified branches are
    /// marked, not discarded. Four runs of 17 plans would therefore hold 68
    /// branches. Discarding each run's disqualified branches before the next run
    /// keeps the active count under the cap, so all four runs derive.
    @Test("four 17-plan no-winner runs all derive when each run's disqualified branches are discarded")
    func migrationRunsStayUnderCapWhenDisqualifiedAreDiscarded() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let codes = (0..<17).map { String(100 + $0) }
        for run in 0..<4 {
            let tag = "cap\(run)"
            let result = try await runMigration(
                dispatcher, tag: tag, entries: [(id: "\(tag)-blank", content: "")],
                latticeCodes: codes)
            let ids = disqualifiedIDs(result)
            #expect(ids.count == 17, "run \(run) must disqualify all 17 plans; got \(ids.count)")
            let discard = try await confirm(dispatcher, winner: nil, discard: ids)
            #expect(discard.objectValue?["isError"] == .bool(false), "run \(run) discard must succeed; got: \(discard)")
            #expect(data(discard)?["status"] == .string("discarded"), "run \(run) discard must report discarded")
        }
    }

    /// Control for V-c. Without the discard step the fourth 17-plan run cannot
    /// derive: the first three runs hold 51 active branches, and the fourth would
    /// take the count past 64, the cap `checkActiveBranchQuota` enforces in
    /// GeniusLocusKit `Verbs/VerbSurface.swift` (`maxActiveBranches`). The wire
    /// refusal is the generic operational envelope and does not name the limit,
    /// so the control then discards the first two runs' 34 branches and shows
    /// the next run derives: the refusal was the branch cap, not another fault.
    /// Two runs are released, not one, because the refused run leaves the
    /// branches it derived before the cap still active, and the concurrent
    /// derivation can carry the count past 64.
    @Test("without discards the fourth 17-plan run is refused as orchestration_unavailable")
    func migrationRunsExceedCapWithoutDiscards() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let codes = (0..<17).map { String(100 + $0) }
        var releasedIDs: [String] = []
        for run in 0..<3 {
            let tag = "held\(run)"
            let result = try await runMigration(
                dispatcher, tag: tag, entries: [(id: "\(tag)-blank", content: "")],
                latticeCodes: codes)
            if run < 2 { releasedIDs += disqualifiedIDs(result) }
        }
        let fourth = try await dispatcher.dispatch(
            name: "moot_migration_run",
            arguments: migrationRunArguments(
                tag: "held3", entries: [(id: "held3-blank", content: "")], latticeCodes: codes))
        try expectOrchestrationUnavailable(fourth, tool: "moot_migration_run")

        #expect(releasedIDs.count == 34, "the first two runs must disqualify all 34 plans; got \(releasedIDs.count)")
        let release = try await confirm(dispatcher, winner: nil, discard: releasedIDs)
        #expect(release.objectValue?["isError"] == .bool(false), "got: \(release)")
        _ = try await runMigration(
            dispatcher, tag: "held4", entries: [(id: "held4-blank", content: "")], latticeCodes: codes)
    }

    /// An empty plan is refused by the recipe (insufficient branches). The
    /// refusal is the typed `orchestration_unavailable` envelope with its fixed
    /// message, and the recipe's own
    /// error text never reaches the wire.
    @Test("moot_migration_run with an empty plan is an orchestration_unavailable refusal")
    func migrationRunEmptyPlanIsOrchestrationUnavailable() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let result = try await dispatcher.dispatch(name: "moot_migration_run", arguments: .object([
            "corpusName": .string("catalog-exercise"),
            "entries": .array([]),
            "plans": .array([]),
        ]))
        try expectOrchestrationUnavailable(result, tool: "moot_migration_run")
    }
}
