import LocusKit

extension RecallCandidateBuffer {
    /// Merge a `RecallHit` into the buffer, attributed to a single source lane bit.
    ///
    /// If the ID is already present, the `sourceMask` is unioned with `sourceBit`
    /// and each score column is updated to the maximum of its current and incoming
    /// value. If the ID is new it is appended. A new ID arriving at a full buffer
    /// is a caller sizing error: it trips an assertion in debug builds and is not
    /// stored.
    ///
    /// - Parameters:
    ///   - hit:       The recall hit to absorb. `hit.id` is the deduplication key.
    ///   - sourceBit: A single-bit mask identifying the contributing lane.
    mutating func merge(hit: RecallHit, sourceBit: UInt16) {
        if let idx = idToIndex[hit.id] {
            sourceMask[idx]   |= sourceBit
            locus[idx]         = max(locus[idx],        hit.score.locus)
            bm25[idx]          = max(bm25[idx],         hit.score.bm25)
            vector[idx]        = max(vector[idx],        hit.score.vector)
            fieldFit[idx]      = max(fieldFit[idx],      hit.score.fieldFit)
            coOccurrence[idx]  = max(coOccurrence[idx],  hit.score.coOccurrence)
            temporal[idx]      = max(temporal[idx],      hit.score.temporal)
            graph[idx]         = max(graph[idx],         hit.score.graph)
            preference[idx]    = max(preference[idx],    hit.score.preference)
            dense[idx]         = max(dense[idx],         hit.score.dense)
            final[idx]         = max(final[idx],         hit.score.final)
            // Hamming distance is not a score column, so it is not max'd: the
            // vector lane is the only producer of a real distance for a given id,
            // and a drawer has one stored engram, so the distance is the same
            // whichever lane re-merges it. Keep the first real (non-sentinel)
            // value; never let a sentinel from a non-vector lane overwrite it.
            if hit.score.hammingDistance != RecallScoreVector.noHammingDistance {
                hammingDistance[idx] = hit.score.hammingDistance
            }
        } else {
            // New candidate: append. Callers size the buffer exactly, so a
            // full buffer here is a sizing bug, never a ranking decision.
            guard count < capacity else {
                assertionFailure("RecallCandidateBuffer: merge past the capacity the caller sized (\(capacity))")
                return
            }
            let idx = count
            idToIndex[hit.id] = idx
            ids[idx]          = hit.id
            sourceMask[idx]   = sourceBit
            locus[idx]        = hit.score.locus
            bm25[idx]         = hit.score.bm25
            vector[idx]       = hit.score.vector
            fieldFit[idx]     = hit.score.fieldFit
            coOccurrence[idx] = hit.score.coOccurrence
            temporal[idx]     = hit.score.temporal
            graph[idx]        = hit.score.graph
            preference[idx]   = hit.score.preference
            dense[idx]        = hit.score.dense
            final[idx]        = hit.score.final
            hammingDistance[idx] = hit.score.hammingDistance
            count += 1
        }
    }
}
