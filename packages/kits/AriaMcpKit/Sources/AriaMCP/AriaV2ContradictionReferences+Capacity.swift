import Foundation
import AriaMCPWire

/// The capacity bounds of the reference custody: retained byte accounting,
/// expiry, least-recently-used eviction, and the refusals a full or expired
/// reference returns.
extension AriaV2ContradictionReferences {
    var retainedBytes: Int { entries.values.reduce(0) { $0 + $1.byteCount } }

    func purgeExpired(now: Date) {
        entries = entries.filter { _, entry in entry.expiresAt > now }
    }

    func evictToFit(
        context: AriaV2Contradictions.AnalysisContext,
        incomingBytes: Int,
        now: Date
    ) {
        while entries.values.filter({ $0.context.callerBinding == context.callerBinding }).count
                >= Self.maximumReferencesPerContext,
              let id = leastRecentlyUsed(where: { $0.context.callerBinding == context.callerBinding }) {
            entries.removeValue(forKey: id)
        }
        while entries.count >= Self.maximumReferences || retainedBytes + incomingBytes > Self.maximumRetainedBytes {
            guard let id = leastRecentlyUsed(where: { _ in true }) else { break }
            entries.removeValue(forKey: id)
        }
        _ = now
    }

    private func leastRecentlyUsed(where predicate: (Entry) -> Bool) -> String? {
        entries
            .filter { predicate($0.value) }
            .min { lhs, rhs in
                lhs.value.lastAccessAt == rhs.value.lastAccessAt
                    ? lhs.key < rhs.key
                    : lhs.value.lastAccessAt < rhs.value.lastAccessAt
            }?
            .key
    }

    func retainedByteCount(
        context: AriaV2Contradictions.AnalysisContext,
        candidates: [AriaV2Contradictions.Candidate]
    ) -> Int {
        context.callerBinding.utf8.count + context.authorizationRevision.utf8.count + 16
            + candidates.reduce(0) { total, candidate in
                total + candidate.candidateID.utf8.count + candidate.pairKey.utf8.count
                    + candidate.sourceMemoryID.utf8.count + candidate.targetMemoryID.utf8.count
                    + (candidate.ruleOrCue?.utf8.count ?? 0) + (candidate.evidenceID?.utf8.count ?? 0) + 16
                    + candidate.proposal.sourceDrawerID.utf8.count
                    + candidate.proposal.targetDrawerID.utf8.count
                    + candidate.proposal.pairKey.utf8.count + 1
                    + candidate.proposal.renewalIdentity.utf8.count
                    + candidate.proposal.label.utf8.count
                    + candidate.proposal.replayIdentity.utf8.count
                    + candidate.proposal.sourceDigest.utf8.count
                    + candidate.proposal.evidenceDigest.utf8.count
            }
    }

    func limitRefusal(_ message: String) -> AriaV2OperationalRefusal {
        .init(code: "analysis_too_large", message: message, retryable: true,
              recovery: .object(["tool": .string(AriaV2Contradictions.huntToolName), "arguments": .object([:])]))
    }

    func expiredRefusal() -> AriaV2OperationalRefusal {
        .init(code: "proposal_expired", message: "This analysis reference expired or was evicted; run a fresh contradiction hunt.", retryable: true,
              recovery: .object(["tool": .string(AriaV2Contradictions.huntToolName), "arguments": .object([:])]))
    }
}
