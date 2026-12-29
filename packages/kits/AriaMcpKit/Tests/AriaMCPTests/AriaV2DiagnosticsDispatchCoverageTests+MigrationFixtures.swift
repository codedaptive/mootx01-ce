// AriaV2DiagnosticsDispatchCoverageTests+MigrationFixtures.swift: the migration run and confirm
// helpers, and the typed orchestration refusal check, shared by the migration pieces.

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

    // MARK: - migration fixtures

    /// The `moot_migration_run` arguments: one plan per lattice code, each with
    /// its own room and a name carrying `tag`, so runs never share a plan name.
    func migrationRunArguments(
        tag: String, entries: [(id: String, content: String)], latticeCodes: [String]
    ) -> JSONValue {
        var entryValues: [JSONValue] = []
        for entry in entries {
            entryValues.append(.object([
                "id": .string(entry.id), "content": .string(entry.content), "tags": .array([]),
            ]))
        }
        var planValues: [JSONValue] = []
        for (index, code) in latticeCodes.enumerated() {
            planValues.append(.object([
                "name": .string("\(tag)-plan-\(index)"),
                "room": .string("\(tag)-room-\(index)"),
                "latticeCode": .string(code),
                "embeddingModelID": .string("test-v1"),
            ]))
        }
        return .object([
            "corpusName": .string("\(tag)-corpus"),
            "entries": .array(entryValues),
            "plans": .array(planValues),
        ])
    }

    /// Runs `moot_migration_run` and returns its data object, asserting the run
    /// itself succeeded. A no-winner run is a success; only the confirm refuses.
    func runMigration(
        _ dispatcher: ToolDispatcher, tag: String,
        entries: [(id: String, content: String)], latticeCodes: [String]
    ) async throws -> [String: JSONValue] {
        let result = try await dispatcher.dispatch(
            name: "moot_migration_run",
            arguments: migrationRunArguments(tag: tag, entries: entries, latticeCodes: latticeCodes))
        #expect(result.objectValue?["isError"] == .bool(false), "run \(tag) must succeed; got: \(result)")
        return try #require(data(result), "run \(tag) must return a data object; got: \(result)")
    }

    /// Calls `moot_migration_confirm`. The winner key is omitted when nil and the
    /// discard key when empty, so the call shape is the one the caller would send.
    func confirm(
        _ dispatcher: ToolDispatcher, winner: String?, discard: [String]
    ) async throws -> JSONValue {
        var arguments: [String: JSONValue] = [:]
        if let winner { arguments["winner_branch_id"] = .string(winner) }
        if !discard.isEmpty { arguments["discard_branch_ids"] = .array(discard.map { .string($0) }) }
        return try await dispatcher.dispatch(name: "moot_migration_confirm", arguments: .object(arguments))
    }

    /// The branch ids a run reports as disqualified, in the order the run gives them.
    func disqualifiedIDs(_ run: [String: JSONValue]) -> [String] {
        (run["disqualified"]?.arrayValue ?? []).compactMap { $0.objectValue?["branch_id"]?.stringValue }
    }

    // MARK: - typed orchestration refusals

    func expectOrchestrationUnavailable(_ result: JSONValue, tool: String) throws {
        #expect(result.objectValue?["isError"] == .bool(true), "\(tool) must refuse; got: \(result)")
        #expect(result.objectValue?["structuredContent"]?.objectValue?["tool"] == .string(tool))
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("orchestration_unavailable"), "\(tool): \(error)")
        #expect(error["message"] == .string("The selected typed orchestration operation is unavailable."), "\(tool): \(error)")
        #expect(error["retryable"] == .bool(true), "\(tool): \(error)")
    }
}
