// AriaV2ContradictionsTests+ProposalReferences.swift: proposal decoding, reference selection and bounds, expiry, and candidate evidence.
import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
import ServingLib

extension AriaV2ContradictionsTests {
    @Test("Proposal decoder requires opaque reference and unique selected candidates")
    func strictProposalDecoder() throws {
        let request = try AriaV2Contradictions.ProposeRequest(arguments: .object([
            "analysis_ref": .string("analysis_opaque"),
            "candidate_ids": .array([.string("candidate_one")]),
        ]))
        #expect(request.candidateIDs == ["candidate_one"])

        for arguments in [
            JSONValue.object(["candidate_ids": .array([.string("candidate_one")])]),
            .object(["analysis_ref": .string("analysis"), "candidate_ids": .array([])]),
            .object(["analysis_ref": .string("analysis"), "candidate_ids": .array([.string("x"), .string("x")])]),
            .object(["analysis_ref": .string("analysis"), "candidate_ids": .array([.string("x")]), "extra": .bool(true)]),
        ] {
            do {
                _ = try AriaV2Contradictions.ProposeRequest(arguments: arguments)
                Issue.record("contradiction proposal accepted invalid arguments")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
            }
        }
    }

    @Test("Reference selection binds caller estate revision and candidate IDs")
    func boundedSelection() async throws {
        let references = AriaV2ContradictionReferences()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let context = AriaV2Contradictions.AnalysisContext(
            estateID: estateID, callerBinding: "caller-a", authorizationRevision: "revision-a"
        )
        let retained = await references.retain(context: context, candidates: [candidate("a")], now: now)
        guard case .result(let hunt) = retained else {
            Issue.record("bounded analysis was not retained")
            return
        }
        let request = try AriaV2Contradictions.ProposeRequest(arguments: .object([
            "analysis_ref": .string(hunt.analysisReference),
            "candidate_ids": .array([.string(hunt.candidates[0].candidateID)]),
            "estate_id": .string(estateID.uuidString.lowercased()),
        ]))
        let resolved = await references.resolve(request: request, context: context, now: now)
        guard case .selected(let selection) = resolved else {
            Issue.record("valid selected reference was refused")
            return
        }
        #expect(selection.candidates.count == 1)

        let stale = AriaV2Contradictions.AnalysisContext(
            estateID: estateID, callerBinding: "caller-a", authorizationRevision: "revision-b"
        )
        let staleResolution = await references.resolve(request: request, context: stale, now: now)
        guard case .refusal(let refusal) = staleResolution else {
            Issue.record("stale revision was accepted")
            return
        }
        #expect(refusal.code == "proposal_stale")
    }

    /// Each retained string independently fills the byte budget: exactly the bound
    /// is accepted, but one extra byte is refused, including all fixed-size charges.
    @Test func retainedByteBoundCountsEveryProposalField() async {
        let fields = [
            "callerBinding", "authorizationRevision", "pairKey", "sourceMemoryID", "targetMemoryID",
            "ruleOrCue", "evidenceID", "proposal.sourceDrawerID", "proposal.targetDrawerID",
            "proposal.pairKey", "proposal.renewalIdentity", "proposal.label", "proposal.replayIdentity",
            "proposal.sourceDigest", "proposal.evidenceDigest",
        ]
        // The counter charges two UUID-sized blocks, the minted candidate ID and
        // one tier byte. Every other string contributes one byte in each case.
        let issuedIDBytes = "candidate_\(estateID.uuidString.lowercased())".utf8.count
        let fixedBytes = 2 * MemoryLayout<uuid_t>.size + issuedIDBytes + MemoryLayout<UInt8>.size
        // Share these buffers across cases rather than allocating a large string per field.
        let atBound = String(repeating: "x", count:
            AriaV2ContradictionReferences.maximumRetainedBytes - fixedBytes - (fields.count - 1))
        let overBound = atBound + "x"
        for field in fields {
            for (extraByte, payload) in [atBound, overBound].enumerated() {
                func value(_ name: String) -> String { name == field ? payload : "x" }
                let context = AriaV2Contradictions.AnalysisContext(
                    estateID: estateID, callerBinding: value("callerBinding"),
                    authorizationRevision: value("authorizationRevision"))
                let proposal = SelectedConflictProposal(
                    sourceDrawerID: value("proposal.sourceDrawerID"),
                    targetDrawerID: value("proposal.targetDrawerID"), pairKey: value("proposal.pairKey"),
                    tier: 1, renewalIdentity: value("proposal.renewalIdentity"), label: value("proposal.label"),
                    replayIdentity: value("proposal.replayIdentity"), sourceDigest: value("proposal.sourceDigest"),
                    evidenceDigest: value("proposal.evidenceDigest"))
                let candidate = AriaV2Contradictions.Candidate(
                    candidateID: "", tier: 1, pairKey: value("pairKey"), sourceMemoryID: value("sourceMemoryID"),
                    targetMemoryID: value("targetMemoryID"), ruleOrCue: value("ruleOrCue"),
                    evidenceID: value("evidenceID"), proposal: proposal)
                let retained = await AriaV2ContradictionReferences().retain(
                    context: context, candidates: [candidate], now: Date(timeIntervalSince1970: 1_700_000_000))
                if extraByte == 0 {
                    guard case .result(let hunt) = retained else {
                        Issue.record("\(field): exactly the retained-byte bound must be accepted")
                        continue
                    }
                    #expect(hunt.candidates.first?.candidateID.utf8.count == issuedIDBytes)
                } else {
                    guard case .refusal(let refusal) = retained else {
                        Issue.record("\(field): one byte over the retained-byte bound must be refused")
                        continue
                    }
                    #expect(refusal.code == "analysis_too_large", "\(field): byte-bound refusal")
                }
            }
        }
    }

    @Test("References expire absolutely and candidates never exceed the hard bound")
    func expiryAndCandidateBounds() async throws {
        let references = AriaV2ContradictionReferences()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let context = AriaV2Contradictions.AnalysisContext(
            estateID: estateID, callerBinding: "caller-a", authorizationRevision: "revision-a"
        )
        let retained = await references.retain(context: context, candidates: [candidate("a")], now: now)
        guard case .result(let hunt) = retained else {
            Issue.record("bounded analysis was not retained")
            return
        }
        let request = try AriaV2Contradictions.ProposeRequest(arguments: .object([
            "analysis_ref": .string(hunt.analysisReference),
            "candidate_ids": .array([.string(hunt.candidates[0].candidateID)]),
        ]))
        let expired = await references.resolve(
            request: request,
            context: context,
            now: now.addingTimeInterval(AriaV2Contradictions.analysisLifetime)
        )
        guard case .refusal(let refusal) = expired else {
            Issue.record("expired reference was accepted")
            return
        }
        #expect(refusal.code == "proposal_expired")

        let tooMany = Array(repeating: candidate("b"), count: AriaV2Contradictions.maximumCandidates + 1)
        let rejected = await references.retain(context: context, candidates: tooMany, now: now)
        guard case .refusal(let limit) = rejected else {
            Issue.record("oversized analysis was retained")
            return
        }
        #expect(limit.code == "analysis_too_large")
    }

    @Test("Proposal entries retain selected candidate mapping and existing tunnel identity")
    func existingProposalResult() {
        let tunnelID = "AAAAAAAA-BBBB-4CCC-8DDD-EEEEEEEEEEEE"
        let tunnel = Tunnel(
            id: tunnelID,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: "source",
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: "target",
            label: "dcp: rule@1 evidence=evidence", kind: .contradicts,
            addedBy: "test", filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )

        let result = AriaV2ContradictionsService.tunnelResult(
            status: "existing", tunnel: tunnel
        ).objectValue
        #expect(result?["candidate_id"] == nil)
        #expect(result?["status"] == .string("existing"))
        #expect(result?["tunnel_id"] == .string(tunnelID.lowercased()))
        #expect(result?["lifecycle"] == .string("active"))
    }

    @Test("Hunt candidates expose bounded paired evidence without changing opaque selection")
    func inspectableCandidate() {
        let sourceID = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
        let targetID = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
        let result = AriaV2ContradictionsService.publicCandidate(
            candidate: candidate("inspect", candidateID: "candidate_opaque"),
            sourceID: sourceID,
            sourceExcerpt: String(repeating: "é", count: 513),
            sourceEventTime: Date(timeIntervalSince1970: 1_700_000_000),
            targetID: targetID,
            targetExcerpt: "The launch window is Tuesday.",
            targetEventTime: Date(timeIntervalSince1970: 1_700_000_500)
        ).objectValue

        #expect(result?["candidate_id"] == .string("candidate_opaque"))
        #expect(result?["reason"] == .string("dcp: rule@1"))
        let source = result?["source"]?.objectValue
        #expect(source?["memory_id"] == .string(sourceID))
        if case .string(let excerpt) = source?["excerpt"] {
            #expect(excerpt.unicodeScalars.count == 512)
        } else {
            Issue.record("source excerpt missing")
        }
        // Every row the AI picks from carries when its event happened.
        #expect(source?["event_time"] == .string("2023-11-14T22:13:20Z"))
        #expect(result?["target"]?.objectValue?["event_time"] == .string("2023-11-14T22:21:40Z"))
        #expect(source?["fetch"]?.objectValue?["tool"] == .string("moot_memory_get"))
        #expect(source?["fetch"]?.objectValue?["arguments"]?.objectValue?["memory_id"] == .string(sourceID))
        #expect(result?["target"]?.objectValue?["memory_id"] == .string(targetID))
    }
}
