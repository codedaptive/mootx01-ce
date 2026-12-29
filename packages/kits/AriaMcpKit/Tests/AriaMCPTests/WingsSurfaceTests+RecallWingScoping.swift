// WingsSurfaceTests+RecallWingScoping.swift: the recall tools advertise an optional
// `wing` argument and succeed with and without it.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension WingsSurfaceTests {

    // MARK: - 3. schema verification — wing argument declared

    /// `moot_memory_search` schema must advertise an optional `wing` property.
    @Test func memorySearchSchemaAdvertisesWingArgument() throws {
        let tool = try #require(
            ToolProjection.tools().first { $0.name == "moot_memory_search" })
        guard case let .object(schema) = tool.inputSchema,
              case let .object(props)? = schema["properties"],
              props["wing"] != nil
        else {
            Issue.record("moot_memory_search schema must expose a `wing` property")
            return
        }
        // wing must be optional — not in required.
        if case let .array(required)? = schema["required"] {
            let names = required.compactMap { v -> String? in
                if case let .string(s) = v { return s }; return nil
            }
            #expect(!names.contains("wing"),
                "moot_memory_search wing must be optional (not in required)")
        }
    }

    /// `moot_recall_precise` schema must advertise an optional `wing` property.
    @Test func recallPreciseSchemaAdvertisesWingArgument() throws {
        let tool = try #require(
            ToolProjection.tools().first { $0.name == "moot_recall_precise" })
        guard case let .object(schema) = tool.inputSchema,
              case let .object(props)? = schema["properties"],
              case let .object(wingProp)? = props["wing"]
        else {
            Issue.record("moot_recall_precise schema must expose a `wing` property")
            return
        }
        guard case let .string(type)? = wingProp["type"] else {
            Issue.record("moot_recall_precise `wing` must have a `type` field")
            return
        }
        #expect(type == "string", "wing must be a string schema; got \(type)")
    }

    /// `moot_recall_shaped` schema must advertise an optional `wing` property.
    @Test func recallShapedSchemaAdvertisesWingArgument() throws {
        let tool = try #require(
            ToolProjection.tools().first { $0.name == "moot_recall_shaped" })
        guard case let .object(schema) = tool.inputSchema,
              case let .object(props)? = schema["properties"],
              case let .object(wingProp)? = props["wing"]
        else {
            Issue.record("moot_recall_shaped schema must expose a `wing` property")
            return
        }
        guard case let .string(type)? = wingProp["type"] else {
            Issue.record("moot_recall_shaped `wing` must have a `type` field")
            return
        }
        #expect(type == "string", "wing must be a string schema; got \(type)")
    }

    // MARK: - 3. behaviour — moot_memory_search

    /// `moot_memory_search` without a `wing` arg must succeed unchanged.
    /// Confirms the default path (no wing filter) is unbroken.
    @Test func memorySearchWithoutWingSucceedsUnchanged() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("arctic fox camouflage snow winter survival"),
                "subject": .string("arctic fox camouflage snow winter survival"),
                "location": .string("wildlife"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("arctic fox")]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "memory_search without wing must succeed; got: \(obj)")
    }

    /// `moot_memory_search` with `wing` = "Agentic Memory" must succeed.
    /// Captured content lands in defaultWingName ("Agentic Memory"), so the
    /// scoped search must not error.
    @Test func memorySearchWithDefaultWingScopedSucceeds() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("wing-scoped-search-agentic-memory"),
                "subject": .string("wing-scoped-search-agentic-memory"),
                "location": .string("wildlife"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("wing-scoped-search-agentic-memory"),
                "wing": .string("Agentic Memory"),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "memory_search scoped to 'Agentic Memory' must succeed; got: \(obj)")
    }

    /// `moot_memory_search` scoped to an empty wing must succeed (no error)
    /// even when no content is in that wing. Empty is a valid result.
    @Test func memorySearchWithEmptyWingScopedSucceeds() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("empty-wing-test"),
                "wing": .string("Projects"),  // wing exists but has no relevant content
            ]))
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "memory_search on an empty wing must succeed with no results, not error")
    }

    // MARK: - 3. behaviour — moot_recall_precise

    /// `moot_recall_precise` without `wing` must succeed unchanged.
    @Test func recallPreciseWithoutWingSucceedsUnchanged() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("black bear foraging berry season omnivore"),
                "subject": .string("black bear foraging berry season omnivore"),
                "location": .string("wildlife"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object([
                "query": .string("black bear"),
                "filter": .string("unconfirmed"),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "recall_precise without wing must succeed; got: \(obj)")
    }

    /// `moot_recall_precise` with `wing` = "Agentic Memory" must succeed.
    /// The wing filter is composed with the existing base filter via Filter.all.
    @Test func recallPreciseWithWingSucceeds() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("mountain lion cougar puma altitude range stealth"),
                "subject": .string("mountain lion cougar puma altitude range stealth"),
                "location": .string("wildlife"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object([
                "query": .string("mountain lion"),
                "filter": .string("unconfirmed"),
                "wing": .string("Agentic Memory"),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "recall_precise scoped to 'Agentic Memory' must succeed; got: \(obj)")
    }

    // MARK: - 3. behaviour — moot_recall_shaped

    /// `moot_recall_shaped` without `wing` must succeed unchanged.
    @Test func recallShapedWithoutWingSucceedsUnchanged() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("wolverine boreal forest solitary wide range"),
                "subject": .string("wolverine boreal forest solitary wide range"),
                "location": .string("wildlife"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_shaped",
            arguments: .object([
                "query": .string("wolverine"),
                "filter": .string("unconfirmed"),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "recall_shaped without wing must succeed; got: \(obj)")
    }

    /// `moot_recall_shaped` with `wing` = "Agentic Memory" must succeed.
    /// The wing filter is composed with the existing base filter via Filter.all.
    @Test func recallShapedWithWingSucceeds() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("snowy owl arctic tundra silent flight prey"),
                "subject": .string("snowy owl arctic tundra silent flight prey"),
                "location": .string("wildlife"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_shaped",
            arguments: .object([
                "query": .string("snowy owl"),
                "filter": .string("unconfirmed"),
                "wing": .string("Agentic Memory"),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "recall_shaped scoped to 'Agentic Memory' must succeed; got: \(obj)")
    }
}
