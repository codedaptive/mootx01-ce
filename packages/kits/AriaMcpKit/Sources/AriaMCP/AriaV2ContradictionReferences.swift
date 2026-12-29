import Foundation
import AriaMCPWire

/// Bounded, in-memory custody for server-issued contradiction analysis
/// references.  It is an actor so LRU eviction and selection resolution are
/// serialized without leaking a reference across authorization contexts.
public actor AriaV2ContradictionReferences {
    public static let maximumReferencesPerContext = 32
    public static let maximumReferences = 256
    public static let maximumRetainedBytes = 16 * 1_024 * 1_024

    struct Entry: Sendable {
        var context: AriaV2Contradictions.AnalysisContext
        var expiresAt: Date
        var lastAccessAt: Date
        var candidates: [AriaV2Contradictions.Candidate]
        var byteCount: Int
    }

    var entries: [String: Entry] = [:]

    public init() {}

    public func retain(
        context: AriaV2Contradictions.AnalysisContext,
        candidates: [AriaV2Contradictions.Candidate],
        now: Date
    ) -> AriaV2Contradictions.HuntRetention {
        purgeExpired(now: now)
        guard candidates.count <= AriaV2Contradictions.maximumCandidates else {
            return .refusal(limitRefusal("An analysis may retain at most 1000 candidates."))
        }

        let analysisReference = "analysis_\(UUID().uuidString.lowercased())"
        let issued = candidates.map { candidate in
            AriaV2Contradictions.Candidate(
                candidateID: "candidate_\(UUID().uuidString.lowercased())",
                tier: candidate.tier,
                pairKey: candidate.pairKey,
                sourceMemoryID: candidate.sourceMemoryID,
                targetMemoryID: candidate.targetMemoryID,
                ruleOrCue: candidate.ruleOrCue,
                evidenceID: candidate.evidenceID,
                proposal: candidate.proposal
            )
        }
        let byteCount = retainedByteCount(context: context, candidates: issued)
        guard byteCount <= Self.maximumRetainedBytes else {
            return .refusal(limitRefusal("This analysis exceeds the 16 MiB retained-reference bound."))
        }

        evictToFit(context: context, incomingBytes: byteCount, now: now)
        guard entries.count < Self.maximumReferences,
              retainedBytes + byteCount <= Self.maximumRetainedBytes,
              entries.values.filter({ $0.context.callerBinding == context.callerBinding }).count
                < Self.maximumReferencesPerContext else {
            return .refusal(limitRefusal("Temporary analysis-reference capacity is exhausted; restart the analysis after references expire."))
        }

        let expiresAt = now.addingTimeInterval(AriaV2Contradictions.analysisLifetime)
        entries[analysisReference] = Entry(
            context: context,
            expiresAt: expiresAt,
            lastAccessAt: now,
            candidates: issued,
            byteCount: byteCount
        )
        return .result(.init(
            analysisReference: analysisReference,
            expiresAt: expiresAt,
            candidates: issued
        ))
    }

    public func resolve(
        request: AriaV2Contradictions.ProposeRequest,
        context: AriaV2Contradictions.AnalysisContext,
        now: Date
    ) -> AriaV2Contradictions.ReferenceResolution {
        purgeExpired(now: now)
        guard var entry = entries[request.analysisReference] else {
            return .refusal(expiredRefusal())
        }
        guard entry.context.callerBinding == context.callerBinding,
              entry.context.estateID == context.estateID else {
            return .refusal(AriaV2OperationalRefusal(
                code: "proposal_mismatch",
                message: "The analysis reference is not valid for this caller or estate.",
                retryable: false
            ))
        }
        guard entry.context.authorizationRevision == context.authorizationRevision else {
            return .refusal(AriaV2OperationalRefusal(
                code: "proposal_stale",
                message: "Authorization or analysis state changed; run a fresh contradiction hunt.",
                retryable: true,
                recovery: .object(["tool": .string(AriaV2Contradictions.huntToolName), "arguments": .object([:])])
            ))
        }
        let byID = Dictionary(uniqueKeysWithValues: entry.candidates.map { ($0.candidateID, $0) })
        let selected = request.candidateIDs.compactMap { byID[$0] }
        guard selected.count == request.candidateIDs.count else {
            return .refusal(AriaV2OperationalRefusal(
                code: "invalid_candidate",
                message: "One or more candidate_ids do not belong to this analysis reference.",
                retryable: false
            ))
        }
        entry.lastAccessAt = now
        entries[request.analysisReference] = entry
        return .selected(.init(
            analysisReference: request.analysisReference,
            expiresAt: entry.expiresAt,
            context: context,
            candidates: selected
        ))
    }
}
