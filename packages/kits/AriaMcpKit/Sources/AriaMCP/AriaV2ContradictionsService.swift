import Foundation
import AriaMCPWire
import GeniusLocusKit
import LocusKit
import ServingLib

/// Selected-surface projection for the contradiction reference flow.  It
/// reaches only the read-only search and the digest-validating atomic lower
/// filing seam; it never dispatches the legacy hunter runner.
public struct AriaV2ContradictionsService: Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let context: AriaV2Contradictions.AnalysisContext
    public let references: AriaV2ContradictionReferences
    public let now: @Sendable () -> Date

    public init(kit: GeniusLocusKit, handle: EstateHandle,
                context: AriaV2Contradictions.AnalysisContext,
                references: AriaV2ContradictionReferences,
                now: @escaping @Sendable () -> Date) {
        self.kit = kit
        self.handle = handle
        self.context = context
        self.references = references
        self.now = now
    }

    public func hunt(_ request: AriaV2Contradictions.HuntRequest) async throws -> JSONValue {
        switch try await AriaV2Contradictions.hunt(
            request: request, context: context, kit: kit, handle: handle,
            references: references, now: now()) {
        case .refusal(let refusal):
            return AriaV2Envelope.refusal(tool: AriaV2Contradictions.huntToolName, error: refusal)
        case .result(let result):
            // The hunt reply reads no argument; the empty object fills the builders' uniform signature.
            let reply = AriaV2ContradictionConfirmation.hunt(arguments: .object([:]), server: .object([
                "analysis_ref": .string(result.analysisReference),
                "expires_at": .string(Self.iso8601(result.expiresAt)),
                "candidates": .array(try await publicCandidates(result.candidates)),
            ]))
            return AriaV2Envelope.success(
                // Effect write: the mutation inventory lists the hunt (it
                // retains an analysis for moot_propose_contradictions), and
                // the catalog effect of every listed tool is write.
                tool: AriaV2Contradictions.huntToolName, effect: .write,
                data: reply.data, meta: ["completeness": .string("incomplete")], compactText: reply.text)
        }
    }

    public func propose(_ request: AriaV2Contradictions.ProposeRequest) async throws -> JSONValue {
        let operationNow = now()
        switch await AriaV2Contradictions.selectForProposal(
            request: request, context: context, references: references, now: operationNow) {
        case .refusal(let refusal):
            return AriaV2Envelope.refusal(tool: AriaV2Contradictions.proposeToolName, error: refusal)
        case .selected(let selected):
            let proposals = selected.candidates.map { candidate in
                SelectedConflictProposal(
                    sourceDrawerID: candidate.proposal.sourceDrawerID,
                    targetDrawerID: candidate.proposal.targetDrawerID,
                    pairKey: candidate.proposal.pairKey,
                    tier: candidate.proposal.tier,
                    renewalIdentity: candidate.proposal.renewalIdentity,
                    label: candidate.proposal.label,
                    replayIdentity: AriaV2Contradictions.replayIdentity(
                        analysisReference: selected.analysisReference, candidateID: candidate.candidateID),
                    sourceDigest: candidate.proposal.sourceDigest,
                    evidenceDigest: candidate.proposal.evidenceDigest)
            }
            guard case .filed(let outcomes) = try await kit.fileSelectedConflictProposalBatch(
                proposals, in: handle, now: operationNow) else {
                return AriaV2Envelope.refusal(tool: AriaV2Contradictions.proposeToolName, error: .init(
                    code: "proposal_stale", message: "A selected candidate changed; run a fresh contradiction hunt.", retryable: true))
            }
            // One outcome per proposal, in `candidate_ids` order (selectForProposal keeps the
            // request order), so the caller joins rows to its ids by position.
            let results = outcomes.map { Self.filedResult(outcome: $0) }
            let reply = AriaV2ContradictionConfirmation.propose(
                arguments: .object([
                    "analysis_ref": .string(request.analysisReference),
                    "candidate_ids": .array(request.candidateIDs.map { .string($0) }),
                ]),
                server: .object([
                    "analysis_ref": .string(selected.analysisReference),
                    "expires_at": .string(Self.iso8601(selected.expiresAt)),
                    "candidates": .array(results),
                ]))
            return AriaV2Envelope.success(
                tool: AriaV2Contradictions.proposeToolName, effect: .write,
                data: reply.data, meta: ["completeness": .string("incomplete")], compactText: reply.text)
        }
    }

    /// One proposal row with a tunnel. The row's position names the caller's candidate, so the
    /// row carries no candidate id.
    static func tunnelResult(status: String, tunnel: Tunnel) -> JSONValue {
        .object([
            "status": .string(status),
            "tunnel_id": .string(tunnel.id.lowercased()),
            "lifecycle": .string(String(describing: tunnel.lifecycle)),
        ])
    }

    private static func iso8601(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }
}
