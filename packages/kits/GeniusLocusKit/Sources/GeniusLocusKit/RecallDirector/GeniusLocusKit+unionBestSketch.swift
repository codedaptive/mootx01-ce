import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Query sketch compiler

    /// Compile a `RecallQuerySketch` from the request and a registered corpus.
    ///
    /// Embeds `request.queryText` into `queryEngram` via the corpus's provider
    /// (Lane A, "random-indexing-v1"). If embedding fails, `queryEngram` is nil
    /// and the RI Hamming lane returns an empty candidate set; the failure is
    /// recorded in `degradedStages` so the caller can surface it.
    ///
    /// Also computes `queryFingerprint` for Lane B ("distillation-features-v1")
    /// via `DistillationPipeline.queryFingerprint` using the capitalization-
    /// heuristic `defaultExtractor`. This is pure computation (no I/O) and
    /// cannot fail; a zero result (no structural features in the query) is
    /// stored as nil so the Lane B search is skipped rather than producing
    /// a meaningless all-zero probe.
    ///
    /// The union-best query sketch and the stages its compile degraded: the
    /// corpus sketch (`compileSketch`) when a corpus is registered; without
    /// one, the frame and the query text with no tokens and no Lane A engram,
    /// the Lane B fingerprint (it needs only the query text; a vector store
    /// may be registered without a corpus) and the lattice anchor, derived
    /// once here (single derivation point). Empty text or a zero fingerprint
    /// stores nil, so the lanes that read them skip.
    internal func unionBestSketch(
        request: GLKRecallRequest, handle: EstateHandle, now: Date
    ) async -> (RecallQuerySketch, [String]) {
        var stages: [String] = []
        if let corpus = corpusKits[handle] {
            let sketch = await compileSketch(
                from: request, corpus: corpus, handle: handle, now: now, degradedStages: &stages)
            return (sketch, stages)
        }
        let text = request.queryText.flatMap { $0.isEmpty ? nil : $0 }
        let fingerprint: Engram? = text.flatMap { t in
            let fp = DistillationPipeline.queryFingerprint(query: t, extractFeatures: DistillationPipeline.defaultExtractor)
            return fp == .zero ? nil : fp
        }
        let anchor: QueryLatticeAnchor.Anchor? = text.flatMap { t in
            let a = QueryLatticeAnchor.derive(from: t)
            return (a.udcCode.isEmpty && a.qid.isEmpty) ? nil : a
        }
        let sketch = RecallQuerySketch(
            frame: request.frame, bitmapPredicates: request.frame.filterChain, queryText: request.queryText,
            queryTokens: [], queryEngram: nil, queryFingerprint: fingerprint, latticeAnchor: anchor)
        return (sketch, stages)
    }

    /// The `_testForceEmbedError` seam (single-use) allows tests to inject an
    /// embed failure without a real corpus error. It affects Lane A only; Lane B
    /// fingerprint computation is unaffected by the embed seam.
    internal func compileSketch(
        from request: GLKRecallRequest,
        corpus: CorpusContentEngine,
        handle: EstateHandle,
        now: Date,
        degradedStages: inout [String]
    ) async -> RecallQuerySketch {
        let text = request.queryText
        var engram: Engram? = nil
        if let t = text, !t.isEmpty {
            // Consume the test seam (single-use).
            let forcedEmbedError = _testForceEmbedError
            _testForceEmbedError = nil
            if let forcedError = forcedEmbedError {
                // Embedding DEGRADED via test seam — Lane A will be dark.
                GLKLog.kit.error(
                    "RecallDirector compileSketch: corpus.embed degraded (forced): \(forcedError, privacy: .public)")
                glkEmit(
                    name: GLKMetricName.corpusEmbedDegraded,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString, "lane": "embed"],
                    now: now
                )
                degradedStages.append("corpus.embed")
            } else {
                do {
                    engram = try await corpus.embed(t)
                } catch {
                    // Embedding DEGRADED — Lane A will be dark for this query.
                    // The query continues on BM25/locus signals.
                    GLKLog.kit.error(
                        "RecallDirector compileSketch: corpus.embed degraded: \(error, privacy: .public)")
                    glkEmit(
                        name: GLKMetricName.corpusEmbedDegraded,
                        value: 1.0,
                        tags: ["estate_id": handle.estateUUID.uuidString, "lane": "embed"],
                        now: now
                    )
                    degradedStages.append("corpus.embed")
                }
            }
        }
        // Inline keyword tokenisation mirrors CorpusDefaultTokenizer.keywordTokens:
        // ASCII-lowercase, split on non-alpha-numeric, minimum word length 2.
        let tokens: [String]
        if let t = text, !t.isEmpty {
            tokens = t.lowercased().components(separatedBy: CharacterSet.alphanumerics.inverted)
                .filter { $0.count >= 2 }
        } else {
            tokens = []
        }
        // Lane B fingerprint: computed from query text via defaultExtractor (pure,
        // no I/O). defaultExtractor matches the extractor `writeStructuralFingerprint`
        // uses when writing "distillation-features-v1" entries, so stored and
        // query fingerprints are self-consistent. A zero result means the query
        // has no structural features; nil is stored so Lane B is skipped rather
        // than executing a zero-probe search (which would return meaningless ranks).
        let queryFingerprint: Engram?
        if let t = text, !t.isEmpty {
            let fp = DistillationPipeline.queryFingerprint(
                query: t,
                extractFeatures: DistillationPipeline.defaultExtractor)
            // Fingerprint256.zero means no features were extracted.
            // Treat as dark lane: nil → Lane B skipped, zero candidates, no penalty.
            queryFingerprint = (fp == .zero) ? nil : fp
        } else {
            queryFingerprint = nil
        }
        // Lattice anchor — derived once here (single derivation point).
        // QueryLatticeAnchor.derive returns Anchor("","") when text is nil/blank
        // or unanchorable; store nil so consumers can branch on presence
        // (same nil-for-dark-lane convention as queryFingerprint).
        let latticeAnchor: QueryLatticeAnchor.Anchor?
        if let t = text, !t.isEmpty {
            let a = QueryLatticeAnchor.derive(from: t)
            latticeAnchor = (a.udcCode.isEmpty && a.qid.isEmpty) ? nil : a
        } else {
            latticeAnchor = nil
        }
        return RecallQuerySketch(
            frame: request.frame,
            bitmapPredicates: request.frame.filterChain,
            queryText: text,
            queryTokens: tokens,
            queryEngram: engram,
            queryFingerprint: queryFingerprint,
            latticeAnchor: latticeAnchor
        )
    }
}
