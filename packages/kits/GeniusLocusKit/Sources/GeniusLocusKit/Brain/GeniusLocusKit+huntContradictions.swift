import Foundation
import LocusKit
import SynapseKit
import SubstrateML
public extension GeniusLocusKit {
    /// Run one contradiction-hunt pass over `handle`.
    ///
    /// - Parameters:
    ///   - handle: Open estate handle.
    ///   - modelID: Embedding-model partition for the DRAWER-keyed lane;
    ///     must match the model used when those vectors were filed.
    ///     Defaults to the standing-signal registration default. When a
    ///     Corpus is registered for the estate, its Drawer-keyed lane is
    ///     ALSO mined under the corpus's own modelID — that is the lane
    ///     the production encode pipeline populates.
    ///   - probeLimit: Maximum vector-indexed item IDs probed this
    ///     pass. The incremental (signal/THETA) callers keep this small;
    ///     the on-demand sweep passes a larger bound.
    ///   - filedAfter: When non-nil, only probes whose drawer was filed
    ///     after this instant are examined — the incremental watermark.
    ///     Neighbours may be any age (a new memory can contradict an old
    ///     one).
    ///   - proximityThreshold: Maximum Hamming distance (0–256) for a
    ///     neighbour to become a candidate pair. Same 64 default as
    ///     `VectorSimilaritySignal` — the cue screen is the precision
    ///     gate, proximity only bounds the candidate set.
    ///   - now: The caller's filing instant for every proposed tunnel.
    func huntContradictions(
        in handle: EstateHandle,
        modelID: String = "minilm-v6",
        probeLimit: Int = 50,
        filedAfter: Date? = nil,
        proximityThreshold: Int = 64,
        now: Date
    ) async throws -> ContradictionHuntReport {
        let estate = try estate(for: handle)
        // One shared retrieval pass (probe sampling + candidate lanes), also
        // used by the tiered search; see `contradictionCandidatePairs`.
        let candidates = try await contradictionCandidatePairs(
            in: handle, modelID: modelID, probeLimit: probeLimit,
            proximityThreshold: proximityThreshold)
        guard candidates.vectorStoreAvailable else {
            return ContradictionHuntReport(
                vectorStoreAvailable: false, probesScanned: 0, pairsScreened: 0,
                proposed: [], borderline: [], deduplicated: 0)
        }
        guard !candidates.probeIDs.isEmpty else {
            return ContradictionHuntReport(
                vectorStoreAvailable: true, probesScanned: 0, pairsScreened: 0,
                proposed: [], borderline: [], deduplicated: 0)
        }
        let candidatePairs = candidates.pairs
        let probeIDs = candidates.probeIDs

        // Durable dedup set: every drawer pair already joined by a
        // contradicts tunnel, any lifecycle, tombstoned included.
        var settledPairs: Set<String> = []
        for tunnel in try await estate.allTunnels() where tunnel.kind == .contradicts {
            if let s = tunnel.sourceDrawerId, let t = tunnel.targetDrawerId {
                settledPairs.insert(Self.pairKey(s, t))
            }
        }

        // Batched late hydration: load every candidate body once.
        let allIDs = Array(Set(candidatePairs.flatMap { [$0.a, $0.b] }))
        var drawersByID: [String: Drawer] = [:]
        if !allIDs.isEmpty {
            for drawer in try await estate.hydrateBodies(ids: allIDs) {
                drawersByID[drawer.id] = drawer
            }
        }

        var probesScanned = 0
        var pairsScreened = 0
        var deduplicated = 0
        var proposed: [ProposedContradiction] = []
        var borderline: [BorderlineContradiction] = []
        probesScanned = probeIDs.count

        for pair in candidatePairs {
            guard let a = drawersByID[pair.a], let b = drawersByID[pair.b],
                  a.tombstonedAt == nil, b.tombstonedAt == nil else { continue }
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the Normal
            // tier (normal + elevated). Restricted/secret rows must not be
            // screened, proposed, or echoed as borderline snippets.
            guard a.adjectiveSensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue,
                  b.adjectiveSensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue
            else { continue }
            // Incremental watermark: at least one side must be new enough.
            if let watermark = filedAfter,
               a.filedAt <= watermark, b.filedAt <= watermark { continue }
            if settledPairs.contains(Self.pairKey(a.id, b.id)) {
                deduplicated += 1
                continue
            }
            pairsScreened += 1

            let cue = ConflictCue.evaluate(a.content, b.content)
            guard cue.kind != .none else { continue }

            if cue.score >= ConflictCue.strongThreshold {
                // Endpoint wings/rooms come from the node tree; a pair
                // whose endpoints cannot be resolved is skipped rather
                // than filed with fabricated coordinates.
                let names = try await estate.resolveNodeNames(
                    parentNodeIds: [a.parentNodeId, b.parentNodeId])
                guard let aNames = names[a.parentNodeId],
                      let bNames = names[b.parentNodeId] else { continue }
                let frame = TunnelCaptureFrame(
                    sourceWing: aNames.wing,
                    sourceRoom: aNames.room,
                    targetWing: bNames.wing,
                    targetRoom: bNames.room,
                    label: "hunter: \(cue.kind.rawValue) score=\(cue.score)",
                    addedBy: "contradiction-hunter",
                    sourceDrawerId: a.id,
                    targetDrawerId: b.id,
                    kind: .contradicts,
                    originClass: .derived,
                    lifecycle: .proposed
                )
                let tunnel = try await captureTunnel(handle, frame, now: now)
                settledPairs.insert(Self.pairKey(a.id, b.id))
                proposed.append(ProposedContradiction(
                    tunnelID: tunnel.id,
                    sourceDrawerID: a.id,
                    targetDrawerID: b.id,
                    cueKind: cue.kind.rawValue,
                    score: cue.score))
            } else if cue.score >= ConflictCue.borderlineThreshold {
                borderline.append(BorderlineContradiction(
                    sourceDrawerID: a.id,
                    targetDrawerID: b.id,
                    cueKind: cue.kind.rawValue,
                    score: cue.score,
                    sourceSnippet: String(a.content.prefix(Self.huntSnippetLimit)),
                    targetSnippet: String(b.content.prefix(Self.huntSnippetLimit))))
            }
        }

        return ContradictionHuntReport(
            vectorStoreAvailable: true,
            probesScanned: probesScanned,
            pairsScreened: pairsScreened,
            proposed: proposed,
            borderline: borderline,
            deduplicated: deduplicated)
    }
}
