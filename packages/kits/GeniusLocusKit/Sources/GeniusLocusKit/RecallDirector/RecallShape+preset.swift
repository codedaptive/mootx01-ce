// Over 150 lines: preset(_:) is one function; splitting its body would be a logic change.
extension RecallShape {
    /// Resolve a named preset to its documented signed-weight shape.
    ///
    /// Returns the shape for a known preset name, or `nil` when the name is not
    /// in `presetNames`. `"balanced"` deliberately resolves to `nil` too — the
    /// uniform, unsteered fusion is the absence of a shape, so a `nil` return for
    /// `"balanced"` and for an unknown name are the SAME thing at the call site
    /// (run recall with no steering). Callers that must distinguish "balanced"
    /// from "unknown" check `presetNames.contains(name)` first.
    ///
    /// The weights below are SENSIBLE, DEFENSIBLE starting points — the
    /// optimizer tunes the exact magnitudes later (recall-architecture: the
    /// optimizer owns weights). They are NOT canon: the contract a preset honours
    /// is its DIRECTION (which lanes it forwards, zeroes, suppresses, inverts, and
    /// how it bounds the frontier), not the literal float. Every key a preset
    /// sets is a key the engine reads (verified in RecallDirector's unionBest
    /// weighted path), so no preset is a silent no-op.
    ///
    /// Leave-one-out is reachable WITHOUT a
    /// dedicated preset: take any forward shape and zero one `dense:<modelID>`
    /// lane (e.g. set `DenseSignal.randomIndexing` to `0`) to ablate exactly
    /// that signal.
    ///
    /// - Parameter name: a preset name from `presetNames`.
    /// - Returns: the resolved shape, or `nil` for `"balanced"` / an unknown name.
    public static func preset(_ name: String) -> RecallShape? {
        switch name {
        // Uniform fusion: the absence of steering. `nil` ⇒ every lane at 1.0.
        case "balanced":
            return nil

        // Exactness: amplify the keyword (bm25) and field-coding (fdc) lanes and
        // forward the dense consensus, then NARROW the frontier so suppression
        // reshapes a tight, high-precision pool. The "find the exact answer" shape.
        case "precise":
            let weights: [String: Float] = ["bm25": 1.5, "dense": 1.2]
            return RecallShape(laneWeights: weights, frontierK: frontierKFloor)

        // Concepts over keywords: amplify the distributional dense lanes
        // (RI and LSA, both always on)
        // and damp the literal keyword lane so semantically related — not
        // lexically identical — memories rise.
        case "conceptual":
            var weights: [String: Float] = ["bm25": 0.5]
            for key in DenseSignal.all { weights[key] = 1.5 }
            return RecallShape(laneWeights: weights)

        // Cast wide: forward every retrieval lane above neutral and WIDEN the
        // frontier to the ceiling so the fused set draws from a deep candidate
        // pool. The "don't miss anything" shape.
        case "broad":
            return RecallShape(
                laneWeights: [
                    "locus": 1.3,
                    "bm25": 1.3,
                    "hamming": 1.3,
                    "dense": 1.3,
                ],
                frontierK: frontierKCeiling)

        // Keyword/field only: amplify bm25 + fdc and ZERO the vector lanes
        // (dense aggregate and 256-bit Hamming) so only literal/field signals
        // vote. The pure-lexical lane.
        case "lexical":
            let weights: [String: Float] = ["bm25": 1.5, "dense": 0, "hamming": 0]
            return RecallShape(laneWeights: weights)

        // Binary-lane metric swap: identical fusion, but the
        // engram lanes score Jaccard set-overlap instead of Hamming
        // symmetric difference. Length-normalized: sparse fingerprints are
        // not penalized for having few bits.
        case "jaccard":
            return RecallShape(binaryMetric: "jaccard")

        // Float-lane metric presets: identical fusion to balanced, but the
        // whole-record float lane uses L2 or dot-product distance instead of
        // the default cosine. Only the distance function changes.
        case "float-l2":
            return RecallShape(floatMetric: "l2")

        // Negative dot product (−Σaᵢbᵢ) as the float-lane distance. Useful
        // for embeddings trained with a dot-product objective where larger
        // inner products indicate higher relevance.
        case "float-dot":
            return RecallShape(floatMetric: "dot")

        // Identical fusion, but the matrixAware O/T signals
        // read the §8.13 exp-decayed projections instead of the counts.
        case "matrix_decayed":
            return RecallShape(matrixWeighting: "decayed")

        // Suppress the literal lanes: ZERO bm25 + fdc so only the distributional
        // and structural lanes decide. The complement of `lexical`.
        case "not_lexical":
            let weights: [String: Float] = ["bm25": 0]
            return RecallShape(laneWeights: weights)

        // Loose association: amplify the two most "associative" distributional
        // signals (RI and NMF) and widen the frontier so loosely-related memories
        // surface. The free-association shape.
        case "associative":
            let weights: [String: Float] = [DenseSignal.randomIndexing: 1.5]
            return RecallShape(laneWeights: weights, frontierK: frontierKCeiling)

        // Dense consensus: forward EVERY per-signal dense lane at full strength
        // (so the consensus fold that builds the `dense` column weighs every
        // distributional provider) and narrow the frontier so the agreed-upon
        // candidates dominate. The "where all the embedding models agree" shape.
        case "consensus":
            var weights: [String: Float] = [:]
            for key in DenseSignal.all { weights[key] = 1.0 }
            return RecallShape(laneWeights: weights, frontierK: frontierKFloor)

        // Single-signal forwarding: amplify ONE distributional dense lane and
        // ZERO its siblings so only that provider's geometry votes. The
        // `*_forward` presets isolate each held provider for ablation/inspection.
        case "ri_forward":
            return singleDenseForward(DenseSignal.randomIndexing)
        case "lsa_forward":
            return singleDenseForward(DenseSignal.lsa)

        // Cheapest vote: boost the 256-bit Hamming lane and set the `dense`
        // weight to 0. RecallDirector still runs floatNearestPerSignal when a
        // corpus and query text are present; the zero weight eliminates the
        // dense column's contribution to the final aggregate score, but dense
        // candidates can still enter the buffer before scoring. Latency-first shape.
        case "fast":
            return RecallShape(
                laneWeights: [
                    "hamming": 1.5,
                    "dense": 0,
                ])

        // Structure-led: amplify the LocusKit bitmap lane so filed structure
        // (wing/room/facet) drives ranking over content similarity.
        case "structural":
            return RecallShape(laneWeights: ["locus": 1.5])

        // Time-led: amplify the MatrixTier temporal-relevance column (a
        // matrixAware-only column — neutral under raw/rrf). "What's relevant now."
        case "temporal":
            return RecallShape(laneWeights: ["temporal": 1.5])

        // Connection-led: amplify the connection-graph column so memories central
        // in the association graph rank up. matrixAware-only.
        case "connection":
            return RecallShape(laneWeights: ["graph": 1.5])

        // Field-led: amplify the co-occurrence column so memories that share
        // filing facets with the query's neighbourhood rank up. matrixAware-only.
        case "field":
            return RecallShape(laneWeights: ["coOccurrence": 1.5])

        // Preference-led: amplify the learned-preference column (Bradley-Terry /
        // RecallTrace) so memories the user has historically favoured rank up.
        // matrixAware-only.
        case "preference":
            return RecallShape(laneWeights: ["preference": 1.5])

        // Diversity: invert the FDC dense lane's objective to FARTHEST so it
        // surfaces the most DISSIMILAR sources, pulling the fused set away from
        // near-duplicates of the query. BM25 and Hamming (Hamming vector lane) are
        // suppressed (negative weight) so lexical near-duplicates cannot rank at
        // the top via keyword or SimHash similarity alone — only FDC farthest and
        // the remaining lanes contribute. The frontier is narrowed to frontierKFloor
        // so the re-rank pool is tight and focused rather than a wide list where
        // duplicates can still cluster. With the dense families dark there is no
        // FDC lane to invert: the preset keeps the suppression and the narrow
        // frontier; `anti_redundant_ri` is the inversion that stays live.
        case "anti_redundant":
            return RecallShape(
                laneWeights: ["bm25": -0.5, "hamming": -0.5],
                frontierK: frontierKFloor)

        // Per-signal anti-similarity: same suppression shape as anti_redundant
        // (bm25/hamming at -0.5, frontier narrowed to the floor) but inverts
        // RI or LSA to FARTHEST
        // instead of FDC. Each variant targets diversity in the corresponding
        // distributional semantic space — useful when FDC structural coding
        // already covers the query and the caller wants distributional diversity.
        case "anti_redundant_ri":
            return RecallShape(
                laneWeights: ["bm25": -0.5, "hamming": -0.5],
                antiSimilarLanes: [DenseSignal.randomIndexing],
                frontierK: frontierKFloor)
        case "anti_redundant_lsa":
            return RecallShape(
                laneWeights: ["bm25": -0.5, "hamming": -0.5],
                antiSimilarLanes: [DenseSignal.lsa],
                frontierK: frontierKFloor)

        // Session-granularity hybrid recall: amplify bm25 (keyword match for
        // conversation fragments), dense (semantic similarity within the
        // session context), and temporal (recency within the session window).
        // The ShapedRecall recipe special-cases this name to route through
        // hybridRecall's scoredLane seam; the shape here represents the
        // per-lane steering for the frame recall pass inside that path.
        // Post-processing applies a bounded temporal-window boost and
        // speaker-aware weighting before the final re-sort — both are
        // applied after the evidence gate, so a zero-evidence hit can never
        // be lifted past a scored hit.
        case "session_hybrid":
            return RecallShape(
                laneWeights: [
                    "bm25": 1.3,
                    "dense": 1.2,
                    "temporal": 1.2,
                ])

        // Multi-column matrix presets: each amplifies two matrixAware columns
        // simultaneously. The two columns reinforce each other in the
        // matrixAware scoring path (SPEC § unionBest weighted-column score).
        // These presets are a no-op under .raw/.rrf (the matrix columns are
        // dark under those scoring strategies).

        // Temporal + co-occurrence: surfaces memories that are BOTH recently
        // relevant AND frequently filed together with the query's neighbourhood.
        // The two matrix signals compound: a drawer that is both recent and
        // frequently co-filed rises ahead of one that is merely one or the other.
        case "temporal_connection":
            return RecallShape(
                laneWeights: [
                    "temporal": 1.5,
                    "coOccurrence": 1.5,
                ])

        // Field-fit + preference: surfaces memories that BOTH match the query's
        // filing facets (FDC field-fit column) AND have been historically favoured
        // by the user (learned-preference column). The compound signal favours
        // drawers the user has reinforced within the query's own filing context.
        case "field_preference":
            return RecallShape(
                laneWeights: [
                    "fieldFit": 1.5,
                    "preference": 1.5,
                ])

        // Column-exclusion presets: one `signal:*` key at 0 each. The
        // excluded column's budget is redistributed (RecallSignalBudget), so the
        // arm measures the ranking WITHOUT the column, not with a zero term.
        case "no_locus":
            return RecallShape(laneWeights: [SignalKey.locus: 0])
        case "no_field_fit":
            return RecallShape(laneWeights: [SignalKey.fieldFit: 0])
        case "no_matrix":
            return RecallShape(laneWeights: [SignalKey.matrix: 0])
        case "no_graph":
            return RecallShape(laneWeights: [SignalKey.graph: 0])
        case "no_preference":
            return RecallShape(laneWeights: [SignalKey.preference: 0])
        case "no_agreement":
            return RecallShape(laneWeights: [SignalKey.agreement: 0])
        case "no_bm25":
            return RecallShape(laneWeights: [SignalKey.bm25: 0])
        case "no_vector":
            return RecallShape(laneWeights: [SignalKey.vector: 0])
        // Span rerank ablation (sheet §8): the stage is skipped and the lexical
        // list enters the pool in BM25 order. No budget slice is involved.
        case "no_encoder":
            return RecallShape(laneWeights: [SignalKey.encoder: 0])

        default:
            return nil
        }
    }

    /// A shape that forwards exactly one dense lane and zeroes its distributional
    /// siblings — the `*_forward` preset body. The named lane is amplified;
    /// every other `DenseSignal.all` key is excluded.
    private static func singleDenseForward(_ forwardKey: String) -> RecallShape {
        var weights: [String: Float] = [:]
        for key in DenseSignal.all {
            weights[key] = (key == forwardKey) ? 1.5 : 0
        }
        return RecallShape(laneWeights: weights)
    }
}
