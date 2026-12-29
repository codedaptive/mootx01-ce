import Foundation

// The span column of the unionBest recall rows (contract sheet §8): a
// retrieval-trained sentence encoder scores EVERY candidate in the buffer by the
// best cosine between the query vector and the item's stored int8 span vectors.
// The cosine is an atomic column the Ranker's formulas read; it is fused into no
// other lane. The stage reads two seams that the estate lifecycle registers per
// estate (`GeniusLocusKit.registerSpanEncoder`): the query-side encoder and the
// span-vector rows. Neither is owned here — the encoder is CorpusKit's
// `SpanEncoder` (sheet §7), the rows are SynapseKit's `vectors_v6` span rows
// (sheet §3) — so the director types them as protocols and the lifecycle
// supplies the conformances: `SpanRerankEncoding`, `SpanVectorReading`,
// `SpanRerankVector`, `SpanRerankInput`, `SpanRerankHit` and `SpanRerankSource`
// sit beside this file; this file holds the stage, `SpanRerankStage`.

/// The stage's constants and pure functions. Kept free of estate state so the
/// parity fixture (`span_rerank_parity.json`, sheet §11) exercises exactly the
/// code the director runs. The constants are public so the lifecycle's
/// registration call can default to them; the functions are the director's.
public enum SpanRerankStage {
    /// Depth of the internal lexical call (sheet §8): the BM25 list every
    /// buffer row's `bm25` column is back-filled from. Production depth: a
    /// coordinator's `lexicalDepth` starts here and only a test lowers it. It is
    /// deliberately NOT the request's `frontierK` (clamped to [64, 256]): the
    /// clamp bounds the candidates the lexical lane proposes, not the depth its
    /// score is read to.
    public static let lexicalDepth = 1000

    /// The registration's head size when the estate manifest carries no
    /// `encoder_head` (sheet §7). The span column scores every buffer row, so
    /// the value bounds nothing at recall; it is kept on the registration for
    /// the manifest key's readers.
    public static let defaultEncoderHead = 30

    /// The stage's arithmetic over rows already read: the best span cosine
    /// per head item against `queryVector`, in span order (cosine
    /// descending, ties by `bm25Rank` ascending). The union-best fetch
    /// encodes the query and reads the span rows once per question and hands
    /// both here; this is the stage's only entry.
    /// An item with no rows, or an empty query vector, produces no hit.
    static func score(
        head: [SpanRerankInput],
        queryVector: [Float],
        rows: [String: [SpanRerankVector]]
    ) -> [SpanRerankHit] {
        guard !head.isEmpty, !queryVector.isEmpty else { return [] }
        var hits: [SpanRerankHit] = []
        for input in head {
            guard let spans = rows[input.itemID], !spans.isEmpty else { continue }
            var best: SpanRerankHit? = nil
            for span in spans {
                // A row whose dimension disagrees with the query vector is not
                // this model's row; it cannot be scored and is skipped.
                guard span.int8.count == queryVector.count else { continue }
                let cosine = dotQuery(queryVector, q: span.int8, scale: span.scale)
                // Strictly greater keeps the lowest span index on an exact tie.
                if best == nil || cosine > best!.cosine {
                    best = SpanRerankHit(
                        itemID: input.itemID, bestSpanIndex: span.index,
                        bestSpanStart: span.startWord, bestSpanEnd: span.endWord,
                        cosine: cosine, bm25Rank: input.bm25Rank,
                        contentVersion: span.contentVersion)
                }
            }
            if let best { hits.append(best) }
        }
        hits.sort { a, b in
            if a.cosine != b.cosine { return a.cosine > b.cosine }
            return a.bm25Rank < b.bm25Rank
        }
        return hits
    }

    /// Cosine between a unit float query `u` and a stored int8 span (sheet §4):
    /// `Σ u_i × q_i × scale`, no renormalisation — the quantisation error is
    /// accepted by ruling. Float32 accumulation in index order.
    static func dotQuery(_ u: [Float], q: [Int8], scale: Float) -> Float {
        var acc: Float = 0
        for i in 0..<min(u.count, q.count) {
            acc += (u[i] * Float(q[i])) * scale
        }
        return acc
    }
}
