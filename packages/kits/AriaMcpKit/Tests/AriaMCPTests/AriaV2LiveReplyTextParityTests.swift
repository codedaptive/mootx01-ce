// AriaV2LiveReplyTextParityTests.swift: the live first-text fixture inventory and the per-vector live reply check.

import ContextDistillLib
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import ServingLib
@testable import AriaMCP

/// Shared first-content text for 67 live replies: 36 vectors call production
/// services below ToolDispatcher through fake or test-seeded lower backends
/// (21 knowledge, 4 orchestration, 8 memory_get and 3 vault_job vectors).
/// No fake constructs an outcome, compactText, or envelope. Another 16 vectors
/// enter ToolDispatcher.dispatch; the 15 recall-echo vectors enter tools/call
/// with an empty estate and explicit limit 3. The fixture pins the complete
/// first text block, not the full wire envelope.
/// The inventory is exhaustive for the cases declared here, not for the dormant
/// LSA-enabled formatter branch: GeniusLocusKit.wingLSAEnabled is a static let
/// false and the production maintenance formatter is private. Testing that
/// alternate build state requires a production seam outside this tests-only unit.
@Suite("ARIA v2 live first-text parity", .scratchDirectory, .serialized)
struct AriaV2LiveReplyTextParityTests {
    struct Vector: Decodable, Sendable {
        let id: String
        let tool: String
        let variant: String
        let text: String
        let query: String?
    }
    struct Fixture: Decodable { let version: Int; let cases: [Vector] }
    static let inventory: [String: [String]] = [
        "reindex": ["empty", "populated"], "palace_import": ["empty"], "json_import": ["empty", "populated"],
        "file_dataset": ["default"], "dataset_query": ["default"], "dataset_stats": ["default"],
        "vault_status": ["default"], "vault_reconcile": ["ready", "applied"],
        "vault_import": ["default"], "vault_export": ["default"],
        "vault_job": ["running", "complete", "failed"], "memory_list": ["empty", "one", "page"],
        "memory_get": ["subject", "distilled", "full", "skim", "skim_multiple", "empty_subject", "empty_distilled", "empty_full"],
        "connection_search": ["empty", "one"], "connection_map": ["empty", "one"],
        "connection_proposals": ["empty", "one"],
        "file_fact": ["default"], "fact_search": ["empty", "one", "canonical_empty", "canonical_one"],
        "retire_fact": ["default"], "review_fact": ["accept", "decline"],
        "fact_timeline": ["empty", "one", "canonical_empty", "canonical_one"],
        "write_journal": ["default"], "read_journal": ["empty", "one"],
        "synthesize": ["default"], "migration_run": ["default"],
        "migration_confirm": ["default"], "federated_recall": ["default"],
        "recall_distilled": ["echo_absent", "echo_false", "echo_true", "echo_line_breaks", "echo_surrounding_spaces"],
        "recall_vague": ["echo_absent", "echo_false", "echo_true", "echo_line_breaks", "echo_surrounding_spaces"],
        "recall_walk": ["echo_absent", "echo_false", "echo_true", "echo_line_breaks", "echo_surrounding_spaces"],
    ]
    static func vectors() throws -> [Vector] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/aria_v2_live_reply_text_parity.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
        try #require(fixture.version == 1)
        let ids = Set(inventory.flatMap { tool, variants in variants.map { tool + "." + $0 } })
        try #require(fixture.cases.count == ids.count)
        try #require(Set(fixture.cases.map(\.id)) == ids)
        try #require(Set(fixture.cases.map(\.tool)) == Set(inventory.keys.map { "moot_" + $0 }))
        for vector in fixture.cases {
            try #require(vector.id == String(vector.tool.dropFirst(5)) + "." + vector.variant)
            try #require(inventory[String(vector.tool.dropFirst(5))]?.contains(vector.variant) == true)
        }
        return fixture.cases
    }

    @Test func fixtureInventoryIsExhaustive() throws {
        #expect(try Self.vectors().count == 67)
        #expect(Self.inventory.count == 30)
    }

    @Test(arguments: try! vectors().filter { $0.query != nil })
    func recallEchoLiveFirstText(_ vector: Vector) async throws {
        try await liveFirstText(vector)
    }

    @Test(arguments: try! vectors().filter { $0.query == nil })
    func liveFirstText(_ vector: Vector) async throws {
        let response: JSONValue
        switch vector.tool {
        case "moot_connection_search", "moot_connection_map", "moot_connection_proposals", "moot_file_fact", "moot_fact_search",
             "moot_retire_fact", "moot_review_fact", "moot_fact_timeline", "moot_write_journal", "moot_read_journal":
            response = try await knowledge(vector)
        case "moot_synthesize", "moot_migration_run", "moot_migration_confirm", "moot_federated_recall":
            response = try await orchestration(vector)
        case "moot_memory_get": response = try await memoryGet(vector)
        case "moot_vault_job": response = try await job(vector)
        default: response = try await selected(vector)
        }
        let isMissingMemory = vector.tool == "moot_memory_get" && vector.variant.hasPrefix("empty_")
        try #require(response.objectValue?["isError"] == .bool(isMissingMemory), "\(vector.id): \(response)")
        if isMissingMemory {
            #expect(response.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("memory_not_found"))
        }
        let content = try #require(response.objectValue?["content"]?.arrayValue)
        let first = try #require(content.first?.objectValue)
        #expect(first["type"] == .string("text"))
        let actual = try #require(first["text"]?.stringValue)
        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue ?? [:]
        var expected = vector.text
        if expected.contains("{job_id}") {
            let id = try #require(data["job_id"]?.stringValue)
            #expect(UUID(uuidString: id)?.uuidString.lowercased() == id)
            expected = expected.replacingOccurrences(of: "{job_id}", with: id)
        }
        if expected.contains("{dense_wings}") {
            let report = try #require(data["maintenance"]?.objectValue)
            if vector.variant == "populated" {
                guard case .integer(let built) = report["lexicon_wing_count"] else { throw LiveTextError.unknownCase(vector.id) }
                #expect(built > 0, "Populated maintenance must exercise a nonzero text count")
            }
            for (token, key) in [("dense_wings", "rebuilt_wing_count"), ("lexicons", "lexicon_wing_count"),
                                 ("rooms_built", "topic_room_count"), ("rooms_owed", "owed_topic_room_count")] {
                guard case .integer(let count) = report[key] else { throw LiveTextError.unknownCase(key) }
                expected = expected.replacingOccurrences(of: "{" + token + "}", with: String(count))
            }
        }
        #expect(!expected.contains("{"), "Unresolved fixture token")
        #expect(actual == expected, "\(vector.id)")
    }

    let estateID = UUID(uuidString: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")!
    let factID = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!
    var context: AriaV2MemoryOperationContext {
        .init(estateID: estateID, callerID: "test", serverIdentity: "test", now: { Date(timeIntervalSince1970: 0) })
    }
}
