import Foundation
import AriaMCPWire
import GeniusLocusKit
import LocusKit
import ServingLib

/// The public candidate rows of a hunt reply: each endpoint hydrated, its
/// provenance and digests checked against the retained proposal.
extension AriaV2ContradictionsService {
    /// Hydrate only the endpoints selected by the read-only hunt, through the
    /// default current/trustworthy/elevated frame. The compact excerpts are
    /// returned to this caller only; the retained proposal cache continues to
    /// contain metadata and digests, never memory bodies or snippets.
    func publicCandidates(
        _ candidates: [AriaV2Contradictions.Candidate]
    ) async throws -> [JSONValue] {
        guard !candidates.isEmpty else { return [] }
        let memoryIDs = try Set(candidates.flatMap { candidate in
            try [memoryUUID(candidate.sourceMemoryID), memoryUUID(candidate.targetMemoryID)]
        })
        let storageIDs = memoryIDs.flatMap { LocusID.spellings($0) }
        let frame = RecallFrame(
            filterChain: [.currentlyBelieve, .trustworthy, .sensitivityAtMost(.elevated)],
            hydrationLevel: .full)
        let loaded = try await kit.getDrawers(in: handle, 
            ids: storageIDs, matchingFrame: frame, hydrationLevel: .full).admissible
        // Keyed by LocusID.key, which one UUID has in every spelling: two
        // stored rows for one id make the finding stale.
        var byKey: [String: Drawer] = [:]
        for drawer in loaded {
            let key = LocusID.key(drawer.id)
            guard byKey[key] == nil else { throw AriaV2ContradictionFailure.staleFinding }
            byKey[key] = drawer
        }
        return try candidates.map { candidate in
            let sourceID = try canonicalMemoryID(candidate.sourceMemoryID)
            let targetID = try canonicalMemoryID(candidate.targetMemoryID)
            guard let source = byKey[LocusID.key(sourceID)], let target = byKey[LocusID.key(targetID)] else {
                throw AriaV2ContradictionFailure.staleFinding
            }
            guard [.normal, .elevated].contains(Sensitivity.failClosed(provenance: source.provenance)),
                  [.normal, .elevated].contains(Sensitivity.failClosed(provenance: target.provenance)) else {
                throw AriaV2ContradictionFailure.staleFinding
            }
            let fresh = try AtomicConflictProposalRequest.digests(
                source: source, target: target, tier: candidate.proposal.tier,
                renewalIdentity: candidate.proposal.renewalIdentity)
            guard fresh.sourceDigest == candidate.proposal.sourceDigest,
                  fresh.evidenceDigest == candidate.proposal.evidenceDigest else {
                throw AriaV2ContradictionFailure.staleFinding
            }
            return Self.publicCandidate(
                candidate: candidate,
                sourceID: sourceID,
                sourceExcerpt: source.content,
                sourceEventTime: source.eventTime,
                targetID: targetID,
                targetExcerpt: target.content,
                targetEventTime: target.eventTime)
        }
    }

    static func publicCandidate(
        candidate: AriaV2Contradictions.Candidate,
        sourceID: String,
        sourceExcerpt: String,
        sourceEventTime: Date,
        targetID: String,
        targetExcerpt: String,
        targetEventTime: Date
    ) -> JSONValue {
        .object([
            "candidate_id": .string(candidate.candidateID),
            "reason": .string(candidate.proposal.renewalIdentity),
            "source": endpoint(memoryID: sourceID, excerpt: sourceExcerpt, eventTime: sourceEventTime),
            "target": endpoint(memoryID: targetID, excerpt: targetExcerpt, eventTime: targetEventTime),
        ])
    }

    /// One end of a contradiction: the memory, its excerpt, and when its
    /// event happened (every row the AI picks from carries it).
    private static func endpoint(memoryID: String, excerpt: String, eventTime: Date) -> JSONValue {
        .object([
            "memory_id": .string(memoryID),
            "excerpt": .string(AriaV2Envelope.compactText(excerpt)),
            "event_time": .string(ResultComposer.iso8601(eventTime)),
            "fetch": .object([
                "tool": .string("moot_memory_get"),
                "arguments": .object(["memory_id": .string(memoryID)]),
            ]),
        ])
    }

    private func memoryUUID(_ raw: String) throws -> UUID {
        guard let id = UUID(uuidString: raw) else {
            throw AriaV2ContradictionFailure.staleFinding
        }
        return id
    }

    private func canonicalMemoryID(_ raw: String) throws -> String {
        try memoryUUID(raw).uuidString.lowercased()
    }
}
