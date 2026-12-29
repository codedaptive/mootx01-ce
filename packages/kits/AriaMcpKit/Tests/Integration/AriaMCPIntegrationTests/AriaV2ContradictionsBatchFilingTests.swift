import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit
import AriaMCPTestSupport
import ServingLib

private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// Batch filing outcomes and storage-fault reporting through the dispatcher.
@Suite("ARIA v2 contradiction batch filing")
struct AriaV2ContradictionsBatchFilingTests {
    private let estateID = UUID(uuidString: "11111111-2222-4333-8444-555555555555")!

    /// A storage fault while filing reaches the caller as the `operation_failed`
    /// envelope (ToolDispatcher+ExecuteV2Core.swift's catch-all), not retryable. The handle is
    /// never opened, so filing throws; the analysis is seeded in the dispatcher's
    /// own reference store, under the dispatcher's context.
    @Test func proposeStorageFaultIsOperationFailed() async throws {
        let now = fixtureCaptureInstant
        let handle = try EstateHandle(manifest: ManifestValues(
            manifestVersion: "1", schemaVersion: "1", estateUUID: estateID.uuidString,
            estateName: "test", ownerIdentifier: "test", latticeCitation: "test",
            frameworkProfile: "test", frameworkProfileDefinition: "{}",
            zoomWindowLow: 0, zoomWindowHigh: 1, accessPosture: 0,
            provenanceDefaults: 0, activeStorageMode: 0, tablesPresent: "",
            createdAt: now, lastModified: now, bitmapLayoutVersion: "1", provenanceBitmapVersion: "1",
            federationGroupID: nil, miningPatternsHash: nil, tinyModelID: nil,
            tinyModelTrainingCorpusSize: nil, operationalBitmapLayouts: nil))
        let dispatcher = ToolDispatcher(
            kit: GeniusLocusKit(), handle: handle,
            environment: [BenchClock.envKey: "2023-11-14T22:13:20Z"])
        // The context ToolDispatcher.executeV2Core gives its contradictions service.
        let context = AriaV2Contradictions.AnalysisContext(
            estateID: estateID, callerBinding: dispatcher.serverIdentity,
            authorizationRevision: "selected-v2-public")
        let retained = await dispatcher.contradictionReferences.retain(
            context: context, candidates: [candidate("a")], now: now)
        guard case .result(let hunt) = retained else {
            Issue.record("analysis must be retained")
            return
        }
        let selected = try #require(hunt.candidates.first)
        let arguments: [String: JSONValue] = [
            "analysis_ref": .string(hunt.analysisReference),
            "candidate_ids": .array([.string(selected.candidateID)]),
        ]
        let request = try AriaV2Contradictions.ProposeRequest(arguments: .object(arguments))
        guard case .selected = await dispatcher.contradictionReferences.resolve(
            request: request, context: context, now: now) else {
            Issue.record("valid analysis must select the candidate")
            return
        }
        let result = try await dispatcher.dispatch(
            name: "moot_propose_contradictions", arguments: .object(arguments))
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("operation_failed"))
        #expect(error["retryable"] == .bool(false))
        let message = try #require(error["message"]?.stringValue)
        #expect(!message.isEmpty)
    }

    private func candidate(_ suffix: String, candidateID: String = "") -> AriaV2Contradictions.Candidate {
        let proposal = SelectedConflictProposal(
            sourceDrawerID: "source-\(suffix)", targetDrawerID: "target-\(suffix)",
            pairKey: "pair-\(suffix)", tier: 1, renewalIdentity: "dcp: rule@1",
            label: "dcp: rule@1", replayIdentity: "",
            sourceDigest: "source", evidenceDigest: "evidence")
        return .init(candidateID: candidateID, tier: 1, pairKey: "pair-\(suffix)",
                     sourceMemoryID: "source-\(suffix)", targetMemoryID: "target-\(suffix)",
                     ruleOrCue: "rule", evidenceID: "evidence", proposal: proposal)
    }

    @Test func proposeStaleAfterGoodCandidateFilesNothing() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "batch-stale")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let (reference, candidates) = try await hunt(dispatcher)
        let firstPair = try pair(candidates[0])
        let secondPair = try pair(candidates[1])
        let changedID = try #require(secondPair.subtracting(firstPair).first)
        let updated = try await kit.setSubjectRepresentation(
            in: handle, drawerId: changedID, subject: "Edited subject",
            pipelineVersion: "test", at: fixtureCaptureInstant)
        #expect(updated == 1)
        let ids = try candidates.map { try #require($0["candidate_id"]?.stringValue) }

        let result = try await runPropose(dispatcher, analysisRef: reference, candidateIDs: ids)
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("proposal_stale"))
        #expect(error["message"] == .string("A selected candidate changed; run a fresh contradiction hunt."))
        #expect(error["retryable"] == .bool(true))
        let tunnels = try await kit.allTunnels(in: handle)
        let pairs = tunnels.map { Set([$0.sourceDrawerId, $0.targetDrawerId].compactMap { $0?.lowercased() }) }
        #expect(!pairs.contains(firstPair), "the first candidate must not be filed when a later candidate is stale")
        #expect(!pairs.contains(secondPair), "the stale second candidate must not be filed")
    }

    @Test func proposeAllFreshFilesEveryCandidate() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "batch-fresh")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let (reference, candidates) = try await hunt(dispatcher)
        let firstPair = try pair(candidates[0])
        let secondPair = try pair(candidates[1])
        let ids = try candidates.map { try #require($0["candidate_id"]?.stringValue) }

        let result = try await runPropose(dispatcher, analysisRef: reference, candidateIDs: ids)
        #expect(result.objectValue?["isError"] == .bool(false))
        let rows = try #require(data(of: result)?["candidates"]?.arrayValue)
        #expect(rows.count == 2)
        #expect(data(of: result)?["analysis_ref"] == nil)
        #expect(rows.allSatisfy { $0.objectValue?["candidate_id"] == nil })
        #expect(rows.compactMap { $0.objectValue?["status"]?.stringValue } == ["created", "created"])
        let tunnels = try await kit.allTunnels(in: handle)
        let pairs = tunnels.map { Set([$0.sourceDrawerId, $0.targetDrawerId].compactMap { $0?.lowercased() }) }
        #expect(pairs.contains(firstPair))
        #expect(pairs.contains(secondPair))
    }

    private func hunt(_ dispatcher: ToolDispatcher) async throws -> (String, [[String: JSONValue]]) {
        let result = try await dispatcher.dispatch(name: "moot_hunt_contradictions", arguments: .object([:]))
        let body = try #require(data(of: result))
        let reference = try #require(body["analysis_ref"]?.stringValue)
        let rows = try #require(body["candidates"]?.arrayValue)
        try #require(rows.count >= 2)
        return (reference, try rows.prefix(2).map { try #require($0.objectValue) })
    }

    private func pair(_ candidate: [String: JSONValue]) throws -> Set<String> {
        Set(try ["source", "target"].map {
            try #require(candidate[$0]?.objectValue?["memory_id"]?.stringValue)
        })
    }

    private func data(of result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }
}
