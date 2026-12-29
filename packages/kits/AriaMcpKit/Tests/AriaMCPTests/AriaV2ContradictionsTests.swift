// AriaV2ContradictionsTests.swift: contradiction reference custody: the replay identity vector, foreign-estate refusals and older hunt evidence.
import Foundation
import Testing
import AriaMCPTestSupport
@testable import AriaMCP
import AriaMCPWire
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
import ServingLib

@Suite("ARIA v2 contradiction reference custody")
struct AriaV2ContradictionsTests {
    let estateID = UUID(uuidString: "11111111-2222-4333-8444-555555555555")!

    @Test func replayIdentityMatchesSharedVector() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/aria_v2_contradiction_replay_identity.json")
            .standardizedFileURL
        let cases = try #require(JSONValue.parse(Data(contentsOf: url)).objectValue?["cases"]?.arrayValue)
        #expect(cases.count == 4)
        for entry in cases {
            let analysisReference = try #require(entry.objectValue?["analysis_ref"]?.stringValue)
            let candidateID = try #require(entry.objectValue?["candidate_id"]?.stringValue)
            let expected = try #require(entry.objectValue?["replay_identity"]?.stringValue)
            #expect(AriaV2Contradictions.replayIdentity(
                analysisReference: analysisReference, candidateID: candidateID) == expected)
        }
    }

    private func dispatchContext() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "foreign-contradiction-estate")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle))
    }

    @Test func huntContradictionsForeignEstateIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await dispatchContext()
        defer { Task { try? await kit.close(handle) } }
        let foreignID = UUID(uuidString: "abcdefab-cdef-abcd-efab-cdefabcdefab")!
        let result = try await dispatcher.dispatch(name: "moot_hunt_contradictions", arguments: .object([
            "estate_id": .string(foreignID.uuidString.lowercased()),
        ]))
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("invalid_argument"))
        #expect(error["message"] == .string("The requested estate is not available to this caller."))
        #expect(error["retryable"] == .bool(false))
        #expect(error["recovery"] == nil)

        let mismatch = try await AriaV2Contradictions.hunt(
            request: .init(arguments: .object([:])),
            context: .init(estateID: foreignID, callerBinding: "test", authorizationRevision: "test"),
            kit: kit, handle: handle, references: AriaV2ContradictionReferences(),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        guard case .refusal(let refusal) = mismatch else {
            Issue.record("A handle/context mismatch must still be refused")
            return
        }
        #expect(refusal.code == "proposal_mismatch")
        #expect(refusal.message == "The requested estate does not match this authorized analysis context.")
    }

    @Test func proposeContradictionsForeignEstateIsInvalidArgument() async throws {
        let (kit, handle, dispatcher) = try await dispatchContext()
        defer { Task { try? await kit.close(handle) } }
        let hunt = try await dispatcher.dispatch(name: "moot_hunt_contradictions", arguments: .object([:]))
        let existingReference = try #require(hunt.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["analysis_ref"]?.stringValue)
        for reference in ["analysis_missing", existingReference] {
            let result = try await dispatcher.dispatch(name: "moot_propose_contradictions", arguments: .object([
                "estate_id": .string("abcdefab-cdef-abcd-efab-cdefabcdefab"),
                "analysis_ref": .string(reference),
                "candidate_ids": .array([.string("candidate_missing")]),
            ]))
            let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(error["code"] == .string("invalid_argument"), "analysis_ref: \(reference)")
            #expect(error["message"] == .string("The requested estate is not available to this caller."))
            #expect(error["retryable"] == .bool(false))
            #expect(error["recovery"] == nil)
        }
        let missing = try await dispatcher.dispatch(name: "moot_propose_contradictions", arguments: .object([
            "analysis_ref": .string("analysis_missing"),
            "candidate_ids": .array([.string("candidate_missing")]),
        ]))
        #expect(missing.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
            == .string("proposal_expired"))
    }

    @Test("V2 hunt finds an older contradiction beyond fifty recent probes")
    func huntIncludesOlderEvidence() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "v2-probe-test")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vectorStorage)
        await kit.registerVectorStore(vectors, for: handle)
        let near = Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
        let far = Fingerprint256(block0: .max, block1: .max, block2: .max, block3: .max)
        var claimIDs = Set<String>()
        for index in 0..<53 {
            let content = index == 0 ? "North warehouse opening time is 08:00."
                : index == 1 ? "North warehouse opening time is 09:00."
                : "Unrelated archive shelf inventory."
            let frame = CaptureFrame(content: content, channel: .typed, room: "Qualification",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test", embeddingModelID: "minilm-v6")
            let drawer = try await kit.capture(handle, frame,
                now: Date(timeIntervalSince1970: 1_700_000_000 + Double(index)))
            try await vectors.addVector(itemID: drawer.id, engram: index < 2 ? near : far,
                modelID: "minilm-v6", modelVersion: "1.0",
                filedAt: Date(timeIntervalSince1970: 1_700_000_000 + Double(index)))
            if index < 2 { claimIDs.insert(drawer.id.lowercased()) }
        }
        let now = Date(timeIntervalSince1970: 1_700_000_100)
        let legacy = try await kit.tieredContradictionSearch(in: handle, topK: 50, probeLimit: 50, now: now)
        #expect(legacy.tier1.isEmpty && legacy.tier2.isEmpty && legacy.tier3.isEmpty)
        let result = try await AriaV2Contradictions.hunt(
            request: .init(arguments: .object(["limit": .integer(1)])),
            context: .init(estateID: handle.estateUUID, callerBinding: "test", authorizationRevision: "test"),
            kit: kit, handle: handle, references: AriaV2ContradictionReferences(), now: now)
        guard case .result(let hunt) = result else { Issue.record("hunt refused old evidence"); return }
        #expect(hunt.candidates.count == 1)
        let candidate = try #require(hunt.candidates.first)
        #expect(Set([candidate.sourceMemoryID.lowercased(), candidate.targetMemoryID.lowercased()]) == claimIDs)
    }

    func candidate(_ suffix: String, candidateID: String = "") -> AriaV2Contradictions.Candidate {
        let proposal = SelectedConflictProposal(
            sourceDrawerID: "source-\(suffix)", targetDrawerID: "target-\(suffix)",
            pairKey: "pair-\(suffix)", tier: 1, renewalIdentity: "dcp: rule@1",
            label: "dcp: rule@1", replayIdentity: "",
            sourceDigest: "source", evidenceDigest: "evidence")
        return .init(candidateID: candidateID, tier: 1, pairKey: "pair-\(suffix)",
                     sourceMemoryID: "source-\(suffix)", targetMemoryID: "target-\(suffix)",
                     ruleOrCue: "rule", evidenceID: "evidence", proposal: proposal)
    }
}
