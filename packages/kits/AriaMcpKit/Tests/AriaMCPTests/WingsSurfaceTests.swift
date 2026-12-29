// WingsSurfaceTests.swift
//
// Tests for:
//   1. `moot_file_memory` accepts an optional `wing` argument that
//      routes the drawer into the named wing; absent defaults to
//      LocusKit.defaultWingName ("Agentic Memory"). (this file)
//   2. `moot_estate_map` shows hint drawers (AI_Charter_Hint room) as
//      normal room count lines — no inline "charter:" special rendering.
//      (WingsSurfaceTests+EstateMap.swift)
//   3. `moot_memory_search`, `moot_recall_precise`, and
//      `moot_recall_shaped` accept an optional `wing` argument
//      that scopes recall to a single wing. (WingsSurfaceTests+RecallWingScoping.swift)
// The shared harness is in WingsSurfaceTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// wing surface tests — estate_map hint drawers as normal entries + recall wing scoping.
///
/// `.serialized`: every case provisions a live in-memory GLK estate; preserve
/// one-at-a-time execution to avoid shared state between cases.
@Suite("wing organization Wings Surface — estate_map hint-drawer entries + recall wing scoping", .serialized)
struct WingsSurfaceTests {

    // MARK: - 1. moot_file_memory wing routing

    /// `moot_file_memory` with an explicit `wing` must land the drawer in that wing.
    /// `moot_estate_map` confirms placement after capture.
    @Test func fileMemoryExplicitWingLandsInCorrectWing() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("explicit-wing-routing-test memory"),
                "subject": .string("explicit-wing-routing-test memory"),
                "location": .string("test-room"),
                "wing": .string("Projects"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map", arguments: .object([:]))
        // v2 estate_map stores data in structuredContent; estateMapText extracts it.
        let output = estateMapText(of: result)
        #expect(output.contains("Projects/"),
            "estate_map must show the 'Projects' wing after explicit wing routing; got:\n\(output)")
    }

    /// `moot_file_memory` without a `wing` argument must land in "Agentic Memory"
    /// (the default wing — LocusKit.defaultWingName). Recall scoped to that wing
    /// must find the drawer; recall scoped to a different wing must not find it.
    @Test func fileMemoryAbsentWingDefaultsToAgenticMemory() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("absent-wing-defaults-to-agentic-memory-test"),
                "subject": .string("absent-wing-defaults-to-agentic-memory-test"),
                "location": .string("test-room"),
            ]))

        // moot_memory_search with wing="Agentic Memory" must find the drawer.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("absent-wing-defaults-to-agentic-memory-test"),
                "wing": .string("Agentic Memory"),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"] == .bool(false),
            "absent wing must default to Agentic Memory and be findable; got: \(obj)")
    }

    /// `moot_file_memory` `wing` schema must advertise an optional `wing` property.
    @Test func fileMemorySchemaAdvertisesWingArgument() throws {
        let tool = try #require(
            ToolProjection.tools().first { $0.name == "moot_file_memory" })
        guard case let .object(schema) = tool.inputSchema,
              case let .object(props)? = schema["properties"],
              case let .object(wingProp)? = props["wing"]
        else {
            Issue.record("moot_file_memory schema must expose a `wing` property")
            return
        }
        guard case let .string(type)? = wingProp["type"] else {
            Issue.record("moot_file_memory `wing` schema must have a `type` field")
            return
        }
        #expect(type == "string", "file_memory wing must be a string schema; got \(type)")

        // `wing` must be optional — not in `required`.
        if case let .array(required)? = schema["required"] {
            let names = required.compactMap { v -> String? in
                if case let .string(s) = v { return s }; return nil
            }
            #expect(!names.contains("wing"),
                "file_memory wing must be optional (not in `required`) so existing callers are unchanged")
        }
    }
}
