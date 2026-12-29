// RecipeToolsSecurityTests.swift: the MCP-boundary security hardening of the recipe tools.
// clampLimit unit tests are here; dispatch-level limit and walk tests are in
// RecipeToolsSecurityTests+LimitDispatch.swift, the dream future-now guard in
// RecipeToolsSecurityTests+DreamNow.swift, the shared estate opener in +Support.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

/// Validates the MCP-boundary security hardening:
/// - Negative/zero limits throw invalidParams (DoS prevention).
/// - Over-ceiling limits are clamped to 500 rather than passed to the substrate.
/// - Dream future-now timestamps more than 24 h ahead are rejected.
///
/// These tests exercise `ToolDispatcher.clampLimit` directly plus end-to-end
/// dispatch of moot_recall_precise, moot_recall_shaped, moot_recall_distilled,
/// and moot_dream through the real dispatcher. No mocks.
@Suite("Recipe tools — security hardening")
struct RecipeToolsSecurityTests {

    // MARK: - clampLimit unit tests

    @Test func clampLimitAbsentReturnsDefault() throws {
        let result = try ToolDispatcher.clampLimit(nil, argument: "limit")
        #expect(result == 20)
    }

    @Test func clampLimitAbsentHonorsCustomDefault() throws {
        let result = try ToolDispatcher.clampLimit(nil, argument: "pool", default: 30)
        #expect(result == 30)
    }

    @Test func clampLimitNegativeThrowsInvalidParams() throws {
        #expect(throws: JSONRPCError.self) {
            try ToolDispatcher.clampLimit(-1, argument: "limit")
        }
    }

    @Test func clampLimitZeroThrowsInvalidParams() throws {
        #expect(throws: JSONRPCError.self) {
            try ToolDispatcher.clampLimit(0, argument: "limit")
        }
    }

    @Test func clampLimitNegativeErrorMessageIsActionable() {
        do {
            _ = try ToolDispatcher.clampLimit(-5, argument: "limit")
            Issue.record("Expected throw")
        } catch let e as JSONRPCError {
            #expect(e.message.contains("limit"))
            #expect(e.message.contains("-5"))
        } catch {
            Issue.record("Wrong error type: \(error)")
        }
    }

    @Test func clampLimitWithinCeilingPassesThrough() throws {
        let result = try ToolDispatcher.clampLimit(42, argument: "limit")
        #expect(result == 42)
    }

    @Test func clampLimitAtCeilingPassesThrough() throws {
        let result = try ToolDispatcher.clampLimit(500, argument: "limit")
        #expect(result == 500)
    }

    @Test func clampLimitOverCeilingClampsTo500() throws {
        let result = try ToolDispatcher.clampLimit(1_000_000, argument: "limit")
        #expect(result == 500)
    }

    @Test func clampLimitCustomCeilingIsHonored() throws {
        let result = try ToolDispatcher.clampLimit(200_000, argument: "walkLength", ceiling: 100_000)
        #expect(result == 100_000)
    }
}
