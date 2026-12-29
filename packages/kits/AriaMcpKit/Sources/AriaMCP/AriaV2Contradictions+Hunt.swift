import Foundation
import AriaMCPWire
import GeniusLocusKit
import LocusKit

/// The hunt and the selection that a proposal files.
extension AriaV2Contradictions {
    /// Refuse a foreign requested estate before checking the handle/context
    /// binding, then run the read-only TieredContradictionSearch and retain
    /// returned finding metadata behind a server-issued opaque reference.
    public static func hunt(
        request: HuntRequest,
        context: AnalysisContext,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        references: AriaV2ContradictionReferences,
        now: Date
    ) async throws -> HuntRetention {
        guard request.estateID == nil || request.estateID == context.estateID else {
            return .refusal(AriaV2OperationalRefusal(
                code: "invalid_argument",
                message: "The requested estate is not available to this caller.",
                retryable: false
            ))
        }
        guard handle.estateUUID == context.estateID else {
            return .refusal(AriaV2OperationalRefusal(
                code: "proposal_mismatch",
                message: "The requested estate does not match this authorized analysis context.",
                retryable: false
            ))
        }
        let report = try await kit.tieredContradictionSearch(
            in: handle, topK: request.limit,
            probeLimit: maximumProbeMemories, now: now)
        let findings = report.tier1 + report.tier2 + report.tier3
        var unissued: [Candidate] = []
        unissued.reserveCapacity(findings.count)
        for finding in findings.prefix(request.limit) {
            // retain mints the analysis reference and candidate id after selection, so hunt
            // uses an empty replay identity. Propose rebuilds it with the real identity;
            // LocusKit refuses an empty identity at filing, so this proposal cannot be filed.
            guard let proposal = try await kit.selectedConflictProposal(for: finding, replayIdentity: "", in: handle) else {
                throw AriaV2ContradictionFailure.staleFinding
            }
            unissued.append(candidateMetadata(finding, proposal: proposal))
        }
        return await references.retain(context: context, candidates: unissued, now: now)
    }

    /// Refuse a foreign requested estate before looking up or purging retained
    /// references, then validate selection without filing anything. Propose files
    /// the whole selection through `fileSelectedConflictProposalBatch`, which
    /// revalidates every selected source/evidence state in one transaction before
    /// persistence: all or nothing.
    public static func selectForProposal(
        request: ProposeRequest,
        context: AnalysisContext,
        references: AriaV2ContradictionReferences,
        now: Date
    ) async -> ReferenceResolution {
        guard request.estateID == nil || request.estateID == context.estateID else {
            return .refusal(AriaV2OperationalRefusal(
                code: "invalid_argument",
                message: "The requested estate is not available to this caller.",
                retryable: false
            ))
        }
        return await references.resolve(request: request, context: context, now: now)
    }

    private static func candidateMetadata(_ finding: TierFinding, proposal: SelectedConflictProposal) -> Candidate {
        Candidate(
            candidateID: "",
            tier: finding.tier.rawValue,
            pairKey: finding.pairKey,
            sourceMemoryID: finding.drawerA,
            targetMemoryID: finding.drawerB,
            ruleOrCue: finding.ruleID ?? finding.cueKind,
            evidenceID: finding.resultID ?? finding.cueKind,
            proposal: proposal
        )
    }
}
