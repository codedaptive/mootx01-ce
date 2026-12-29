// FirstPartyInProcessProviderTests+RealExecutor.swift: the real executor behind the public initializer: fact review, fact search filters and proposals.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension FirstPartyInProcessProviderTests {

    @Test func realExecutorRefusesReviewOperationsUnderRestrictedPolicies() async throws {
        let estate = try await makeEstateSession()
        let metadata = KGFactExtractionMetadata(
            evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
            sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
            extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "", operationalBitmap: KGFact.provisionalMask)
        let fact = try await estate.kit.captureKGFact(estate.handle, id: UUID().uuidString, subject: "s", predicate: "p", object: "o", extraction: metadata, now: Date(timeIntervalSince1970: 0))
        for policy in [FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any),
                       FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly)] {
            let entry = await FirstPartyInProcessProvider(estateSession: estate, provider: FirstPartyProviderExecutor(),
                                                           recallPolicyAuthority: FixedAuthority(policy: policy))
            let calls: [(String, JSONValue)] = [
                ("moot_review_fact", .object(["fact_id": .string(fact.id), "decision": .string("accept")])),
                ("moot_connection_proposals", .object([:])),
            ]
            for (name, arguments) in calls {
                let result = try await entry.callTool(name: name, arguments: arguments, compatibility: FirstPartyInProcessProvider.compatibility)
                #expect(result.objectValue?["isError"] == .bool(true))
                #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("recall_policy_restricted"))
                #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["message"] == .string("The active recall policy does not permit this operation."))
            }
        }
        let stored = try #require(try await estate.kit.recallKGFacts(estate.handle).first { $0.id == fact.id })
        #expect(stored.isProvisional)
        #expect(stored.state == .active)
        try await estate.kit.close(estate.handle)
    }

    @Test(arguments: ["provisional", "accepted"])
    func realExecutorFiltersFactsByReviewState(filter: String) async throws {
        let estate = try await makeEstateSession()
        let metadata = KGFactExtractionMetadata(
            evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
            sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
            extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "", operationalBitmap: KGFact.provisionalMask)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await estate.kit.captureKGFact(estate.handle, id: "11111111-1111-4111-8111-111111111111",
            subject: "Maya", predicate: "lives_in", object: "Oslo", now: now)
        _ = try await estate.kit.captureKGFact(estate.handle, id: "22222222-2222-4222-8222-222222222222",
            subject: "Maya", predicate: "age", object: "34", extraction: metadata, now: now)
        _ = try await estate.kit.captureKGFact(estate.handle, id: "33333333-3333-4333-8333-333333333333",
            subject: "Maya", predicate: "works_at", object: "Acme", extraction: metadata, now: now)
        let entry = await FirstPartyInProcessProvider(estateSession: estate)
        let outcome = try await entryOutcome(entry, name: "moot_fact_search",
            arguments: .object(["filter": .string(filter)]), compatibility: FirstPartyInProcessProvider.compatibility)
        guard case .dispatched(let result) = outcome else {
            Issue.record("the current tuple must dispatch fact search with filter \(filter): \(outcome)")
            try await estate.kit.close(estate.handle)
            return
        }
        #expect(result.objectValue?["isError"] == .bool(false))
        let rows = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["facts"]?.arrayValue)
        let ids = Set(rows.compactMap { $0.objectValue?["fact_id"]?.stringValue })
        if filter == "provisional" {
            #expect(ids == Set(["22222222-2222-4222-8222-222222222222", "33333333-3333-4333-8333-333333333333"]))
            #expect(rows.count == 2)
            for row in rows { #expect(row.objectValue?["provisional"] == .bool(true)) }
        } else {
            #expect(ids == Set(["11111111-1111-4111-8111-111111111111"]))
            #expect(rows.count == 1)
            for row in rows { #expect(row.objectValue?["provisional"] == .bool(false)) }
        }
        try await estate.kit.close(estate.handle)
    }

    @Test func version12RefusesFactSearchReviewFilterBeforeDispatch() async throws {
        let compatibility: JSONValue = .object([
            "contract_version": .string("1.2.0"), "aria_supported_version": .string("v2"),
            "capability_digest": .string("7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06"),
        ])
        let outcomes = try await runBothPaths(name: "moot_fact_search",
            arguments: .object(["filter": .string("provisional")]), compatibility: compatibility)
        #expect(outcomes.daemon == outcomes.entry)
        let error = try #require(outcomes.entry.refusal)
        #expect(error.code == -32602)
        #expect(error.data?.objectValue == [
            "code": .string("invalid_argument"), "path": .string("$.filter"),
            "message": .string("filter on moot_fact_search requires FirstPartyProvider 1.3.0"),
            "correction": .string("Send contract_version 1.3.0 to use the review-state filter."),
        ])
        #expect(outcomes.daemonCalls.isEmpty)
        #expect(outcomes.entryCalls.isEmpty)
    }

    @Test func realExecutorAcceptsAndDeclinesProvisionalFacts() async throws {
        let estate = try await makeEstateSession()
        let metadata = KGFactExtractionMetadata(
            evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
            sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
            extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "", operationalBitmap: KGFact.provisionalMask)
        let entry = await FirstPartyInProcessProvider(estateSession: estate)
        for decision in ["accept", "decline"] {
            let fact = try await estate.kit.captureKGFact(estate.handle, id: UUID().uuidString, subject: "s", predicate: "p", object: decision, extraction: metadata, now: Date(timeIntervalSince1970: 0))
            let id = fact.id.lowercased()
            let result = try await entry.callTool(name: "moot_review_fact",
                arguments: .object(["fact_id": .string(id), "decision": .string(decision)]),
                compatibility: FirstPartyInProcessProvider.compatibility)
            #expect(result.objectValue?["isError"] == .bool(false))
            let text = decision == "accept" ? "Accepted fact." : "Declined and retired fact."
            #expect(result.objectValue?["structuredContent"]?.objectValue?["data"] == .object([:]))
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(text))
            let activeFacts = try await estate.kit.recallKGFacts(estate.handle)
            if decision == "accept" {
                let accepted = try #require(activeFacts.first { $0.id == fact.id })
                #expect(!accepted.isProvisional)
                #expect(accepted.state == .active)
            } else {
                #expect(!activeFacts.contains { $0.id == fact.id })
            }
        }
        try await estate.kit.close(estate.handle)
    }

    @Test func realExecutorCannotReviewFactWithRestrictedSource() async throws {
        let estate = try await makeEstateSession()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let source = try await estate.kit.capture(estate.handle, CaptureFrame(
            content: "restricted source", channel: .typed, room: "Room", latticeAnchor: .udc("000"),
            addedBy: "test", embeddingModelID: "test", sensitivity: .normal, wing: "Wing"), now: now)
        let metadata = KGFactExtractionMetadata(
            evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
            sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
            extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "", operationalBitmap: KGFact.provisionalMask)
        let fact = try await estate.kit.captureKGFact(estate.handle, id: UUID().uuidString, subject: "s", predicate: "p", object: "o", sourceDrawerID: source.id, extraction: metadata, now: now)
        try await estate.kit.mutate(estate.handle, .init(rowID: source.id, kind: .correctSensitivity(.restricted)), now: now)
        let entry = await FirstPartyInProcessProvider(estateSession: estate)
        let result = try await entry.callTool(name: "moot_review_fact",
            arguments: .object(["fact_id": .string(fact.id), "decision": .string("accept")]),
            compatibility: FirstPartyInProcessProvider.compatibility)
        #expect(result.objectValue?["isError"] == .bool(true))
        let stored = try #require(try await estate.kit.recallKGFacts(estate.handle).first { $0.id == fact.id })
        #expect(stored.isProvisional)
        #expect(stored.state == .active)
        try await estate.kit.close(estate.handle)
    }

    @Test func realExecutorListsVisibleProposalsOfDifferentKinds() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "provider-proposals")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let locus = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        func capture(_ content: String, _ sensitivity: AdjectiveSensitivity) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "Room", latticeAnchor: .udc("000"),
                addedBy: "test", embeddingModelID: "test", sensitivity: sensitivity, wing: "Wing"), now: now)
        }
        let anchor = try await capture("anchor", .normal)
        let visible = try await capture("visible", .normal)
        let hidden = try await capture("hidden", .normal)
        let tunnels: [(Int, TunnelKind, TunnelLifecycle, String)] = [
            (1, .references, .proposed, visible.id), (2, .blocks, .proposed, visible.id),
            (3, .references, .active, visible.id), (4, .references, .proposed, hidden.id),
        ]
        for (index, kind, lifecycle, target) in tunnels {
            _ = try await locus.addTunnelAudited(Tunnel(id: String(format: "00000000-0000-4000-8000-%012d", index),
                sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: anchor.id, targetWing: "Wing", targetRoom: "Room", targetDrawerId: target,
                label: "proposal", kind: kind, adjectiveBitmap: 0, operationalBitmap: Int64(lifecycle.rawValue) << 3,
                provenanceBitmap: 0, addedBy: "test", filedAt: now, tombstonedAt: nil, removedByBatch: nil, orderKey: nil), changedBy: "test", now: now)
        }
        #expect(try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .int(
                (hidden.adjectiveBitmap & ~Int64(0x3f << 6)) | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6))],
            where: .eq(Column(table: "drawers", name: "id"), .text(hidden.id))) == 1)
        let entry = await FirstPartyInProcessProvider(estateSession: .init(kit: kit, handle: handle))
        let reply = try await entry.callTool(name: "moot_connection_proposals", arguments: .object([:]), compatibility: FirstPartyInProcessProvider.compatibility)
        #expect(reply.objectValue?["isError"] == .bool(false))
        #expect(reply.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Found 2 proposed connections."))
        let rows = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["edges"]?.arrayValue)
        #expect(rows.count == 2)
        #expect(rows.compactMap { $0.objectValue?["lifecycle"]?.stringValue } == ["proposed", "proposed"])
        #expect(Set(rows.compactMap { $0.objectValue?["kind"]?.stringValue }) == Set(["references", "blocks"]))
        try await kit.close(handle)
    }

    // MARK: - Real executor

    @Test("the real executor behind the public initializer captures, reads and recalls with the current tuple")
    func realExecutorAnswersCurrentTupleCalls() async throws {
        let estate = try await makeEstateSession()
        let entry = await FirstPartyInProcessProvider(estateSession: estate)
        let compatibility = FirstPartyInProcessProvider.compatibility

        let captured = try await entry.callTool(
            name: "moot_file_memory",
            arguments: captureArguments,
            compatibility: compatibility)
        #expect(captured.objectValue?["isError"] == .bool(false))
        let memoryID = try #require(
            captured.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)

        let read = try await entry.callTool(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string(memoryID)]),
            compatibility: compatibility)
        #expect(read.objectValue?["isError"] == .bool(false))

        let recall = try await entry.callTool(
            name: "moot_recall_precise",
            arguments: .object(["query": .string("in-process capture")]),
            compatibility: compatibility)
        #expect(recall.objectValue?["isError"] == .bool(false))
    }
}
