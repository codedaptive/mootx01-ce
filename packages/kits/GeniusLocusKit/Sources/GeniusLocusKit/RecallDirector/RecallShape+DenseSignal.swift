extension RecallShape {
    // MARK: - Named preset roster

    /// The `dense:<modelID>` lane keys. `encoder` and `key(forModelID:)` name
    /// the encoder's registry model id in every build. The whole-record
    /// provider keys (e.g. `randomIndexing`, `lsa`) name the exact `modelID`
    /// strings the CorpusKit providers ship (CorpusKitProviders/*Provider.swift),
    /// so a typo in a provider id surfaces as a build error, not a silent no-op.
    public enum DenseSignal {
        /// Random-Indexing distributional provider — `"random-indexing-v1"`.
        public static let randomIndexing = "dense:random-indexing-v1"
        /// Latent-Semantic-Analysis provider — `"lsa-v1"`.
        public static let lsa = "dense:lsa-v1"
        /// The span rerank encoder lane, keyed by the floor model's registry id
        /// (contract sheet §1: `<model>-w<window_words>`). The stage reads the
        /// key for whichever model is ACTIVE via `key(forModelID:)`; this
        /// constant is the floor model's spelling for presets and docs.
        public static let encoder = "dense:minilm-l6-v2-w60"

        /// The lane key for a model id: `"dense:<modelID>"`. One spelling for
        /// the dense consensus fold and the span rerank weight alike.
        public static func key(forModelID modelID: String) -> String { "dense:\(modelID)" }

        /// The distributional dense lane keys in stable canonical order: RI then LSA.
        /// Used by `consensus`/`broad` presets to forward every distributional signal.
        public static let all: [String] = [randomIndexing, lsa]
    }
}
