// GLKRecallMode: the recall lane a GLKRecallRequest routes through.

/// The recall lane a GLKRecallRequest routes through.
///
/// Five modes are defined. The Rust coordinator's `recall_scored`
/// implementation executes the mode semantics:
///
///   `LocusOnly`   — bitmap-index scan through LocusKit.
///   `CorpusOnly`  — BM25 + vector lanes via registered CorpusKit/SynapseKit.
///   `Hybrid`      — locus + BM25 + vector lanes, RRF-fused (k=60).
///   `UnionBest`   — all lanes with union profile and greedy MMR deduplication.
///   `NodeTreeNative` — host-tree topology path (see below).
///
/// For CorpusOnly/Hybrid: the BM25 and vector lanes activate only with a
/// `Corpus` registered via `EstateCoordinator::register_corpus`; a
/// `VectorStore` (`register_vector_store`) adds the vector lanes beside it.
/// Without a Corpus, CorpusOnly refuses with `RecallLaneUnavailable(Corpus)`
/// under FailClosed; under AllowDegraded it runs the LocusOnly recall under a
/// LocusOnly plan, with the `corpusOnly.degraded` stage first. Hybrid fuses
/// its locus lane alone under the Shape's locus weight. UnionBest takes no
/// such fallback: it runs its full pipeline over the lanes that are registered.
///
/// `NodeTreeNative` activates the host-tree topology path: a registered
/// `NodeTopologyProvider` is called once per recall start (G1), the result
/// frozen, and the containment edges unioned with estate tunnel edges
/// before the StructureGraph is handed to the structural lenses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GLKRecallMode {
    /// Bitmap-index scan through LocusKit only.
    LocusOnly,
    /// BM25 keyword scan through CorpusKit only.
    CorpusOnly,
    /// Combined LocusKit bitmap + CorpusKit BM25 + vector lane.
    Hybrid,
    /// Union results from all available lanes, greedy MMR deduplication.
    UnionBest,
    /// Host tree topology path. The coordinator calls the registered
    /// NodeTopologyProvider's tree_edges(scope=None) exactly once at
    /// recall start (G1), freezes the result, and unions containment
    /// edges with estate tunnel edges. For drawer retrieval, delegates
    /// to the LocusOnly bitmap lane (tree edges feed the structural lens
    /// path via the recall_tunnels surface, not the scored drawer path).
    /// When no provider is registered, behaves identically to LocusOnly.
    NodeTreeNative,
}

impl GLKRecallMode {
    /// camelCase string tag for this mode.
    pub fn raw_value(&self) -> &'static str {
        match self {
            Self::LocusOnly      => "locusOnly",
            Self::CorpusOnly     => "corpusOnly",
            Self::Hybrid         => "hybrid",
            Self::UnionBest      => "unionBest",
            Self::NodeTreeNative => "nodeTreeNative",
        }
    }
}
