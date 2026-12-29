// AriaV2LiveReplyTextParityTests+Support.swift: the drivers that produce live replies from production services over test-seeded lower backends (knowledge, orchestration, memory_get, vault_job), and the error they throw for a vector they do not handle.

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

extension AriaV2LiveReplyTextParityTests {
    func knowledge(_ v: Vector) async throws -> JSONValue {
        let backend = LiveTextKnowledgeBackend(count: v.variant.hasSuffix("one") ? 1 : 0)
        let service = AriaV2KnowledgeJournalService(backend: backend, context: context)
        let canonical: JSONValue = .object(["source_states": .array([.string("current")])])
        switch v.tool {
        case "moot_connection_search": return try await service.connectionSearch(arguments: .object(["memory_id": .string(factID.uuidString)]))
        case "moot_connection_map": return try await service.connectionMap(arguments: .object(["memory_id": .string(factID.uuidString)]))
        case "moot_connection_proposals": return try await service.connectionProposals(arguments: .object([:]))
        case "moot_file_fact": return try await service.fileFact(arguments: .object(["subject": .string("s"), "predicate": .string("p"), "object": .string("o")]))
        case "moot_fact_search": return try await service.factSearch(arguments: v.variant.hasPrefix("canonical_") ? canonical : .object([:]))
        case "moot_retire_fact": return try await service.retireFact(arguments: .object(["fact_id": .string(factID.uuidString)]))
        case "moot_review_fact": return try await service.reviewFact(arguments: .object(["fact_id": .string(factID.uuidString), "decision": .string(v.variant)]))
        case "moot_fact_timeline":
            var args = v.variant.hasPrefix("canonical_") ? canonical.objectValue! : [:]
            args["subject"] = .string("s")
            return try await service.factTimeline(arguments: .object(args))
        case "moot_write_journal": return try await service.writeJournal(arguments: .object(["content": .string("entry")]))
        case "moot_read_journal": return try await service.readJournal(arguments: .object([:]))
        default: throw LiveTextError.unknownCase(v.id)
        }
    }

    func orchestration(_ v: Vector) async throws -> JSONValue {
        let service = AriaV2Orchestration(provider: LiveTextOrchestrationProvider(), context: .init(
            estateID: estateID, serverIdentity: "test", sessionID: "test", now: { Date(timeIntervalSince1970: 0) }))
        switch v.tool {
        case "moot_synthesize": return try await service.synthesize(arguments: .object(["query": .string("grounded")]))
        case "moot_migration_run": return try await service.runMigration(arguments: .object([
            "corpusName": .string("fixture"),
            "entries": .array([.object(["id": .string("one"), "content": .string("fixture")])]),
            "plans": .array([.object(["name": .string("flat"), "room": .string("Planning"), "latticeCode": .string("001"), "embeddingModelID": .string("fixture")])]),
        ]))
        case "moot_migration_confirm": return try await service.confirmMigration(arguments: .object(["winner_branch_id": .string(factID.uuidString)]))
        case "moot_federated_recall": return try await service.federatedSearch(arguments: .object([:]))
        default: throw LiveTextError.unknownCase(v.id)
        }
    }

    func memoryGet(_ v: Vector) async throws -> JSONValue {
        let empty = v.variant.hasPrefix("empty_")
        let multiple = v.variant == "skim_multiple"
        let service = AriaV2MemoryOperations(backend: LiveTextMemoryBackend(empty: empty), context: context,
                                             referenceExpansionLimits: .init(maxBytes: 8_388_608, maxRatio: 64))
        let depth = empty ? String(v.variant.dropFirst(6)) : (multiple ? "skim" : v.variant)
        var args: [String: JSONValue] = ["depth": .string(depth)]
        if multiple {
            args["memory_ids"] = .array([.string(factID.uuidString), .string("cccccccc-cccc-4ccc-8ccc-cccccccccccc")])
        } else { args["memory_id"] = .string(factID.uuidString) }
        return try await service.get(arguments: .object(args))
    }

    func job(_ v: Vector) async throws -> JSONValue {
        let registry = VaultJobRegistry()
        let id = try await registry.checkAndRegister(kind: .export, vaultPath: "/fixture", maxJobs: 1)
        switch v.variant {
        case "running": break
        case "complete": await registry.complete(jobID: id, result: .exported(.init(noteCount: 1, exportedAt: "1970-01-01T00:00:00Z")))
        case "failed": await registry.fail(jobID: id, errorMsg: "fixture failure")
        default: throw LiveTextError.unknownCase(v.id)
        }
        let result = try await AriaV2DataMobility(authority: AriaV2VaultLifecycleAuthority(jobRegistry: registry))
            .execute(tool: v.tool, arguments: .object(["job_id": .string(id)]))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["status"] == .string(v.variant))
        return result
    }
}

private struct LiveTextKnowledgeBackend: AriaV2KnowledgeJournalBackend {
    let count: Int
    private var fact: AriaV2KnowledgeFact {
        .init(factID: UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!, subject: "s", predicate: "p", object: "o", sourceMemoryID: nil, eventTime: Date(timeIntervalSince1970: 0), state: "active")
    }
    private var edges: [AriaV2KnowledgeTunnel] {
        Array(repeating: .init(tunnelID: fact.factID, fromID: fact.factID, toID: nil, kind: "references", lifecycle: "active"), count: count)
    }
    func canonicalFactQuery(_ query: FactQuery, context: AriaV2MemoryOperationContext, requestedSourceIDs: [String]?, sourceIDExact: String?, subjectExact: String?) async throws -> FactQueryPage? {
        let id = fact.factID.uuidString.lowercased()
        let canonical = try JSONDecoder().decode(KGFactCanonicalValue.self, from: Data(#"{"catalogID":"catalog","catalogDigest":"digest","shapeID":"work","predicateID":"p","valueType":"text","normalizedValue":"o","assertionKind":0,"polarity":"positive","modality":"factual","payloadVersion":3}"#.utf8))
        let row = FactQueryRecord(
            fact: .init(id: id, subject: "s", predicate: "p", object: "o", sourceDrawerID: id, filedAt: context.now()),
            canonicalValue: canonical,
            source: .init(sourceID: id, sourceRevision: "fixture", currentState: .current, visibleSuccessorIDs: [], sourceTimestamp: context.now(), evidenceAvailable: false))
        return .init(facts: Array(repeating: row, count: count), nextCursor: nil, enumerationComplete: true, coverage: .unavailable, snapshotRevision: "fixture")
    }
    func connectionSearch(_ request: AriaV2ConnectionSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { edges }
    func connectionMap(_ request: AriaV2ConnectionMapRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] { edges }
    func connectionProposals(_ request: AriaV2ConnectionProposalsRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] {
        Array(repeating: .init(tunnelID: fact.factID, fromID: fact.factID, toID: nil, kind: "references", lifecycle: "proposed"), count: count)
    }
    func fileFact(_ request: AriaV2FileFactRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeFact { fact }
    func factSearch(_ request: AriaV2FactSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] { Array(repeating: fact, count: count) }
    func retireFact(_ request: AriaV2RetireFactRequest, context: AriaV2MemoryOperationContext) async throws {}
    func reviewFact(_ request: AriaV2ReviewFactRequest, context: AriaV2MemoryOperationContext) async throws {}
    func factTimeline(_ request: AriaV2FactTimelineRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact] { Array(repeating: fact, count: count) }
    func writeJournal(_ request: AriaV2WriteJournalRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeJournalEntry { .init(agentName: "test", entry: request.content, writtenAt: context.now()) }
    func readJournal(_ request: AriaV2ReadJournalRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeJournalEntry] { Array(repeating: .init(agentName: "test", entry: "entry", writtenAt: context.now()), count: count) }
}

private struct LiveTextMemoryBackend: AriaV2MemoryBackend {
    let empty: Bool
    private var record: AriaV2MemoryRecord {
        let id = UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")!
        return .init(memoryID: id, subject: "Subject", content: "Content", wing: "Wing", room: "Room", filedAt: Date(timeIntervalSince1970: 0), eventTime: Date(timeIntervalSince1970: 0), lineageID: id, provenance: "mcp", isAuthorized: true)
    }
    func file(_ request: AriaV2FileMemoryRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2MemoryRecord { record }
    func search(_ request: AriaV2MemorySearchRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2SearchResult { .init(records: [(record, 1)], answerBlock: nil, totalCount: 1) }
    func get(_ request: AriaV2MemoryGetRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2MemoryRecord] {
        if empty { return [] }
        return request.memoryIDs.map { id in
            .init(memoryID: id, subject: "Subject", content: "Content", wing: "Wing", room: "Room", filedAt: context.now(), eventTime: context.now(), lineageID: id, provenance: "mcp", isAuthorized: true)
        }
    }
}

private struct LiveTextOrchestrationProvider: AriaV2OrchestrationProvider {
    private var id: UUID { UUID(uuidString: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb")! }
    func synthesize(_ request: AriaV2SynthesizeRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2SynthesisData { .init(summary: "grounded", cues: [], results: []) }
    func runMigration(_ request: AriaV2RunMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationData { .init(reports: [], winnerBranchID: id, winnerPlanName: "flat", rankings: [], disqualified: []) }
    func confirmMigration(_ request: AriaV2ConfirmMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationConfirmationData { .init(promotedBranchID: request.winnerBranchID, discardedBranchIDs: [], discardOutcomes: []) }
    func federatedSearch(_ request: AriaV2FederatedSearchRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2FederatedSearchData { .init(sourceEstateID: id, requesterEstateID: context.estateID, grantID: id, results: []) }
}

enum LiveTextError: Error { case unknownCase(String) }
