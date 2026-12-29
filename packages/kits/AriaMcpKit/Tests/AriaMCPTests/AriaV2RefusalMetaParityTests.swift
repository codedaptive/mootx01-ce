// AriaV2RefusalMetaParityTests.swift
//
// Every v2 refusal carries meta: build_id and capability_digest
// as this serve's moot_help reports them, the tool's catalog effect, and
// completeness "incomplete". One refusal of each kind against the shared
// fixture Tests/Conformance/aria_v2_refusal_meta_parity.json: the frozen
// refusal, a read and a write operation's own refusal, and an argument the
// operation refuses after decode.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 refusal meta parity fixture", .serialized)
struct AriaV2RefusalMetaParityTests {

    private func makeDispatcher(posture: EstatePosture) async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-refusal-meta-parity")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_VAULT": "1"], posture: posture)
    }

    private func fixtureCases() throws -> [JSONValue] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/aria_v2_refusal_meta_parity.json")
            .standardizedFileURL
        let root = try JSONValue.parse(Data(contentsOf: url))
        return try #require(root.objectValue?["cases"]?.arrayValue)
    }

    /// The serve identity a client compares a refusal against: moot_help's meta.
    private func identity(_ dispatcher: ToolDispatcher) async throws -> (buildID: JSONValue?, digest: JSONValue?) {
        let help = try await dispatcher.dispatch(name: "moot_help", arguments: .object([:]))
        let meta = help.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue
        return (meta?["build_id"], meta?["capability_digest"])
    }

    @Test func malformedTemporalBoundsPrecedeForeignEstateAdmission() async throws {
        let dispatcher = try await makeDispatcher(posture: .live)
        for key in ["from", "to"] {
            do {
                _ = try await dispatcher.dispatch(name: "moot_recall_temporal", arguments: .object([
                    "query": .string("window probe"),
                    "estate_id": .string("abcdefab-cdef-abcd-efab-cdefabcdefab"),
                    key: .string("June 2024"),
                ]))
                Issue.record("Malformed \(key) must throw before foreign-estate runner admission")
            } catch let error as JSONRPCError {
                #expect(error.code == -32602)
                let message = "Argument '\(key)' must be an ISO-8601 date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ)."
                #expect(error.message == message)
                #expect(error.data == .object([
                    "code": .string("invalid_argument"),
                    "message": .string(message),
                    "path": .string("$.\(key)"),
                ]))
            }
        }
    }

    @Test("every fixture refusal carries the fixture error and the four-member meta")
    func refusalMetaMatches() async throws {
        let cases = try fixtureCases()
        let expectedLabels: Set<String> = [
            "precise malformed common start date", "composed malformed common start date",
            "moment malformed common start date", "composed gathered unit missing span score",
            "unknown precise composition", "unknown shaped preset",
            "unknown recall filter", "unknown temporal selector",
            "topic routed missing room", "lexicon expanded missing wing",
            "unknown compression", "unknown preservation", "compression work limit",
            "foreign recall estate", "empty scoped cue", "composed time window missing end date",
            "memory_list_foreign_estate", "hunt_contradictions_foreign_estate",
            "propose_contradictions_foreign_estate",
            "frozen refusal of a mutating tool",
            "read operation: unknown memory on moot_memory_get",
            "write operation: unknown memory on correct_exportability",
            "argument refused after decode: malformed event-window bound",
            "foreign estate moot_lens_keystones",
            "foreign estate moot_lens_constellation",
            "foreign estate moot_lens_free_association",
            "foreign estate moot_lens_bias",
            "foreign estate moot_lens_cohesion",
            "foreign estate moot_lens_contradiction",
            "foreign estate moot_lens_theme_weather",
            "foreign estate moot_lens_latent_themes",
            "foreign estate moot_lens_drift",
            "foreign estate moot_lens_trust_synthesis",
            "foreign estate moot_lens_partial_cue",
            "foreign estate moot_lens_anticipate",
            "foreign estate moot_lens_node_motion",
            "foreign estate moot_lens_successors",
            "foreign estate moot_lens_overlap",
            "foreign estate moot_lens_divergence",
            "foreign estate moot_lens_associations",
            "foreign estate moot_lens_concepts",
            "foreign estate moot_lens_apriori",
            "foreign estate moot_lens_moment",
            "foreign estate moot_lens_rhythm",
            "foreign estate moot_lens_precedence",
            "foreign estate moot_lens_complexity",
            "foreign estate moot_file_memory",
            "foreign estate moot_memory_get",
            "foreign estate moot_memory_search",
            "foreign estate moot_update_memory",
            "foreign estate moot_withdraw_memory",
            "foreign estate moot_erase_memory",
            "foreign estate moot_confirm_memory",
            "foreign estate moot_move_memory",
            "foreign estate moot_link_memories",
            "foreign estate moot_review_tunnel",
            "foreign estate precedes user-only accept on moot_update_memory",
            "foreign estate moot_recall_temporal",
            "foreign estate moot_recall_connected",
            "foreign estate moot_recall_shaped",
            "foreign estate moot_recall_scoped",
            "foreign estate moot_recall_composed",
            "foreign estate moot_recall_distilled",
            "foreign estate moot_recall_vague",
            "foreign estate moot_recall_walk",
            "foreign estate moot_recall_shaped explicit signal",
        ]
        let labels = try cases.map { try #require($0.objectValue?["label"]?.stringValue) }
        try #require(!cases.isEmpty && cases.count == expectedLabels.count)
        try #require(Set(labels) == expectedLabels, "unknown, duplicate or missing refusal fixture case")
        let live = try await makeDispatcher(posture: .live)
        let frozen = try await makeDispatcher(posture: .frozen)
        // Filing setup memories cannot change either serve's catalog or build
        // identity. Discover each once; every case still checks its own meta.
        let liveIdentity = try await identity(live)
        let frozenIdentity = try await identity(frozen)
        for entry in cases {
            let object = entry.objectValue ?? [:]
            let label = object["label"]?.stringValue ?? "?"
            let dispatcher = object["frozen"] == .bool(true) ? frozen : live
            if let setup = object["setup"] {
                let fields = try #require(setup.objectValue)
                try #require(Set(fields.keys) == ["memories"])
                let memories = try #require(fields["memories"]?.arrayValue)
                try #require(!memories.isEmpty)
                for memory in memories {
                    let record = try #require(memory.objectValue)
                    try #require(Set(record.keys) == ["content", "subject", "location"])
                    for key in ["content", "subject", "location"] {
                        try #require(record[key]?.stringValue?.isEmpty == false)
                    }
                    let filed = try await dispatcher.dispatch(name: "moot_file_memory", arguments: memory)
                    try #require(filed.objectValue?["isError"] != .bool(true), "\(label): setup must file a real memory")
                }
            }
            let (buildID, digest) = object["frozen"] == .bool(true) ? frozenIdentity : liveIdentity
            #expect(buildID != nil && digest != nil, "\(label): moot_help names the serve")
            let result = try await dispatcher.dispatch(
                name: object["tool"]?.stringValue ?? "", arguments: object["arguments"] ?? .object([:]))
            let structured = result.objectValue?["structuredContent"]?.objectValue
            #expect(result.objectValue?["isError"] == .bool(true), "\(label): isError")
            #expect(structured?["error"] == object["error"], "\(label): error \(result)")
            let expectedMeta: JSONValue = .object([
                "build_id": buildID ?? .null,
                "capability_digest": digest ?? .null,
                "effect": object["effect"] ?? .null,
                "completeness": .string("incomplete"),
            ])
            #expect(structured?["meta"] == expectedMeta, "\(label): meta \(String(describing: structured?["meta"]))")
        }
    }
}
