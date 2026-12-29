import Foundation
import GeniusLocusKit
import Testing
@testable import AriaMCP

@Suite("ARIA v2 local reference and event-window contracts")
struct AriaV2ReferenceContractTests {
    @Test func contextCapacityEvictsTheLeastRecentReferenceAndRequiresRestart() async throws {
        let references = AriaV2ContradictionReferences()
        let context = AriaV2Contradictions.AnalysisContext(
            estateID: UUID(), callerBinding: "caller-1-policy-7", authorizationRevision: "revision-1")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        #expect(AriaV2ContradictionReferences.maximumReferencesPerContext == 32)
        var hunts: [AriaV2Contradictions.HuntResult] = []
        for index in 0..<32 {
            guard case .result(let hunt) = await references.retain(
                context: context, candidates: [candidate()], now: now.addingTimeInterval(Double(index))) else {
                Issue.record("a reference within the per-context cap must be retained")
                return
            }
            hunts.append(hunt)
        }
        // Refresh the oldest insertion so eviction must use access order.
        guard case .selected = try await references.resolve(
            request: request(for: hunts[0]), context: context, now: now.addingTimeInterval(32)) else {
            Issue.record("a live reference must resolve before the cap is exceeded")
            return
        }
        guard case .result(let newest) = await references.retain(
            context: context, candidates: [candidate()], now: now.addingTimeInterval(33)) else {
            Issue.record("the next reference must evict the least recently accessed entry")
            return
        }
        guard case .refusal(let refusal) = try await references.resolve(
            request: request(for: hunts[1]), context: context, now: now.addingTimeInterval(40)) else {
            Issue.record("the least recently accessed reference must require a restart")
            return
        }
        #expect(refusal.code == "proposal_expired")
        let survivors = [hunts[0]] + Array(hunts.dropFirst(2)) + [newest]
        #expect(survivors.count == 32)
        for hunt in survivors {
            guard case .selected(let selection) = try await references.resolve(
                request: request(for: hunt), context: context, now: now.addingTimeInterval(40)) else {
                Issue.record("every reference still within the cap must remain selectable")
                continue
            }
            #expect(selection.candidates == hunt.candidates)
        }
    }

    @Test func selectedUnknownCandidateIsRejectedWithoutSubstitution() async throws {
        let references = AriaV2ContradictionReferences()
        let context = AriaV2Contradictions.AnalysisContext(
            estateID: UUID(), callerBinding: "caller-1-policy-7", authorizationRevision: "revision-1")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        guard case .result(let hunt) = await references.retain(context: context, candidates: [candidate()], now: now) else {
            Issue.record("the analysis must be retained before selecting an unknown candidate")
            return
        }
        let selected = try #require(hunt.candidates.first)
        let mixed = try AriaV2Contradictions.ProposeRequest(arguments: .object([
            "analysis_ref": .string(hunt.analysisReference),
            "candidate_ids": .array([.string(selected.candidateID), .string("different-candidate")]),
        ]))
        guard case .refusal = await AriaV2Contradictions.selectForProposal(
            request: mixed, context: context, references: references, now: now.addingTimeInterval(1)) else {
            Issue.record("an unknown candidate must refuse the entire selection, not substitute a recorded candidate")
            return
        }
        // A valid selection remains possible: the refusal above is not expiry
        // and did not replace or consume the recorded candidate.
        guard case .selected(let valid) = try await AriaV2Contradictions.selectForProposal(
            request: request(for: hunt), context: context, references: references, now: now.addingTimeInterval(1)) else {
            Issue.record("the original recorded candidate must still be selectable")
            return
        }
        #expect(valid.candidates == [selected])
    }

    @Test func intersectNarrowsAndReportsNoOverlap() {
        func instant(_ milliseconds: Int) -> Date {
            Date(timeIntervalSince1970: Double(milliseconds) / 1_000)
        }
        let window = AriaV2EventWindow.Window(start: instant(100), end: instant(200))
        #expect(window.intersect(instant(50)...instant(150)) == instant(100)...instant(150))
        #expect(window.intersect(instant(150)...instant(300)) == instant(150)...instant(200))
        #expect(window.intersect(instant(300)...instant(400)) == nil)
        let open = AriaV2EventWindow.Window(start: nil, end: instant(200))
        #expect(open.intersect(instant(50)...instant(300)) == instant(50)...instant(200))
    }

    private func request(for hunt: AriaV2Contradictions.HuntResult) throws -> AriaV2Contradictions.ProposeRequest {
        try .init(arguments: .object([
            "analysis_ref": .string(hunt.analysisReference),
            "candidate_ids": .array(hunt.candidates.map { .string($0.candidateID) }),
        ]))
    }

    private func candidate() -> AriaV2Contradictions.Candidate {
        .init(
            candidateID: "", tier: 2, pairKey: "pair", sourceMemoryID: "source", targetMemoryID: "target",
            ruleOrCue: "negation_asymmetry@1", evidenceID: "evidence",
            proposal: SelectedConflictProposal(
                sourceDrawerID: "source", targetDrawerID: "target", pairKey: "pair", tier: 2,
                renewalIdentity: "tier2:negation_asymmetry@1", label: "contradicts", replayIdentity: "",
                sourceDigest: "source-digest", evidenceDigest: "evidence-digest"))
    }
}
