import LocusKit

extension GeniusLocusKit {
    /// Build the unionBest pool (GENIUSLOCUSKIT_SPEC "Pool ceiling"): admit
    /// every distinct proposal of every lane under `ceiling`, the lane lists
    /// as read before their presentation caps (`proposedBM25`,
    /// `proposedVector`; the capped lists when nil), then merge into a buffer
    /// sized to exactly the admitted count: the capped lists' hits in the
    /// fixed lane order locus, graph, bm25, hamming, dense, each with its
    /// lane's source bit, then every other admitted proposal (cut by a cap)
    /// as a row with no source bit and zero columns, which the fetch's fills
    /// back-fill. The buffer never drops a merge: the only bound is the
    /// ceiling, and the admission says what it dropped.
    ///
    /// - Parameters:
    ///   - locusSlice: The locus lane's browse rows in rank order (empty under a question).
    ///   - graphHits: The graph lane's neighbours in discovery order.
    ///   - bm25Hits, vectorHits, denseHits: The capped, sorted lane lists.
    ///   - proposedBM25, proposedVector: The lexical and Hamming lists before
    ///     their caps; nil when the capped lists are the whole proposal.
    ///   - frontierK: The frontier, for the locus rank ramp.
    ///   - ceiling: `recallPoolCeiling` in production; tests pass a small one.
    /// - Returns: The merged buffer and the admission that sized it.
    static func buildRecallPool(
        locusSlice: [LocusKit.Drawer], graphHits: [RecallHit], bm25Hits: [RecallHit],
        vectorHits: [RecallHit], denseHits: [RecallHit],
        proposedBM25: [RecallHit]? = nil, proposedVector: [RecallHit]? = nil,
        frontierK: Int, ceiling: Int
    ) -> (pool: RecallCandidateBuffer, admission: RecallPoolAdmission) {
        let scored: ([RecallHit]) -> [(id: String, score: Float)] = { hits in
            hits.map { (id: $0.id, score: $0.score.final) }
        }
        let allBM25 = proposedBM25 ?? bm25Hits
        let allVector = proposedVector ?? vectorHits
        let admission = RecallPoolAdmission.admit(
            locus: locusSlice.map(\.id), graph: graphHits.map(\.id),
            bm25: scored(allBM25), hamming: scored(allVector), dense: scored(denseHits),
            ceiling: ceiling)
        var buffer = RecallCandidateBuffer(capacity: admission.admittedCount)
        for (idx, drawer) in locusSlice.enumerated() where admission.admits(drawer.id) {
            // The locus ramp: rank 0 scores 1.0, each later rank 1/frontierK less.
            let locusScore = locusRankScore(rank: idx, frontierK: frontierK)
            buffer.merge(hit: RecallHit(id: drawer.id, drawer: drawer, sources: [.locusBitmap],
                                        score: RecallScoreVector(locus: locusScore, bm25: 0, vector: 0, fieldFit: 0,
                                                                 coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                                                                 redundancyPenalty: 0, final: locusScore),
                                        explanation: ["locusBitmap"]),
                         sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        }
        for hit in graphHits where admission.admits(hit.id) {
            buffer.merge(hit: hit, sourceBit: RecallCandidateBuffer.bitLocusGraph)
        }
        for hit in bm25Hits where admission.admits(hit.id) {
            buffer.merge(hit: hit, sourceBit: RecallCandidateBuffer.bitCorpusBM25)
        }
        for hit in vectorHits where admission.admits(hit.id) {
            buffer.merge(hit: hit, sourceBit: RecallCandidateBuffer.bitVectorHamming)
        }
        for hit in denseHits where admission.admits(hit.id) {
            buffer.merge(hit: hit, sourceBit: RecallCandidateBuffer.bitVectorDense)
        }
        // The proposals a cap cut: in the pool, in no capped list.
        for id in (allBM25 + allVector).map(\.id)
        where admission.admits(id) && buffer.idToIndex[id] == nil {
            buffer.merge(hit: RecallHit(id: id, drawer: nil, sources: [],
                                        score: RecallScoreVector(locus: 0, bm25: 0, vector: 0, fieldFit: 0,
                                                                 coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                                                                 redundancyPenalty: 0, final: 0),
                                        explanation: []),
                         sourceBit: 0)
        }
        return (buffer, admission)
    }
}
