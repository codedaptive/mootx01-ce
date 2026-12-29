import Foundation
import LocusKit
import SynapseKit
import CorpusKit

/// Vector-similarity signal — architecture spec §11.2 row 6.
///
/// What it does: reads the estate's VectorStore on schedule, finds row
/// pairs whose embeddings have drifted into similarity proximity since
/// the last pass, and emits `associate` proposals for each candidate pair.
///
/// How pairs are found: the emit closure samples up to `probeLimit` most
/// recently filed item IDs via `VectorStore.recentItemIDs(limit:)`,
/// retrieves each row's engram via `getVector(itemID:modelID:)`, and calls
/// `VectorStore.findNearest(probe:modelID:limit:)` to locate nearby
/// vectors. Pairs within `proximityThreshold` Hamming distance (default
/// 64 — 25% of 256 bits) are deduplicated and emitted as `AssociationFrame`
/// values. The association row has no weight column; `weight: 0.0` is passed
/// to the frame and discarded at the `associate` verb.
///
/// The probe window is one-sided: probes are recency-sampled (newest first),
/// while neighbors are searched across the whole estate. Two dormant old
/// items will never pair unless one of them was probed while recent. This
/// is the documented limitation the `probeLimit` parameter exists to relieve
/// — callers such as the dream associate step and the benchmark protocol v2
/// can widen the window when a full-estate sweep is warranted.
///
/// TWO model populations are mined: Drawer-keyed rows under the caller's
/// `modelID` (bespoke lanes and
/// test-planted vectors), and — when a `CorpusContentEngine` is supplied —
/// Drawer-keyed rows under CorpusKit's own model ID. Shared-content 1.1 keys
/// both directly by canonical Drawer ID, so no passage-to-Drawer identity map
/// exists. Both lanes deduplicate on Drawer-pair keys.
///
/// Routing: every emission goes through the `associate` verb at the
/// verb boundary, which records the provenance bit `vector_similarity`
/// per architecture spec §2.5 / cookbook §2.5 (provenance bitmap
/// amendments — bit 3 vector_similarity).
public enum VectorSimilaritySignal {

    /// Default cadence in seconds.
    public static let defaultCadenceSeconds: TimeInterval = 3_600

    /// Stable name surfaced in `SignalReport.name`.
    public static let signalName = "vector-similarity"

    /// Maximum Hamming distance (0-256) for a pair to qualify as a
    /// proximity candidate. 64 = 25% of 256 bits — empirically
    /// separates meaningful semantic similarity from noise at the
    /// SimHash scale used by this substrate.
    public static let defaultProximityThreshold: Int = 64

    /// Default number of item IDs sampled per pass from the VectorStore.
    /// Bounded to keep each fire O(N·K) in the number of
    /// stored vectors rather than quadratic: 50 probes × 5 neighbours
    /// = 250 distance comparisons per pass. Callers that need a wider
    /// or narrower window pass an explicit `probeLimit` to `spec(...)`.
    public static let defaultProbeLimit: Int = 50

    /// Build the VectorSimilaritySignal spec for production use.
    ///
    /// The VectorStore is captured by the emit closure and queried via
    /// `recentItemIDs` + `getVector` + `findNearest` on each
    /// pass. When the store is empty (e.g. during tests that have not
    /// filed any vectors) the pass produces zero candidate pairs and
    /// emits only a summary diagnostic.
    ///
    /// - Parameters:
    ///   - vectorStore: The estate's `VectorStore`. Caller opens the
    ///     VectorStore schema before passing. The store's lifecycle is
    ///     owned by the caller.
    ///   - modelID: The embedding model whose stored vectors are scanned.
    ///     Must match the `modelID` used when filing embeddings via
    ///     `VectorStore.addVector(itemID:engram:modelID:modelVersion:filedAt:)`.
    ///   - proximityThreshold: Maximum Hamming distance (0-256) for a
    ///     pair to qualify as an association candidate. Default 64.
    ///   - corpus: The estate's `CorpusContentEngine`, when registered.
    ///     Enables its Drawer-keyed model population. `nil` scans only the
    ///     caller-selected `modelID` population.
    ///   - corpusIndexState: The index state of that Corpus, when registered.
    ///     Each pass drops the content CorpusKit has tombstoned from its probes
    ///     and neighbours (`LiveContentFilter`); `nil` filters nothing.
    ///   - probeLimit: Maximum number of item IDs sampled from the
    ///     VectorStore on each pass via `recentItemIDs(limit:)`. Default
    ///     `defaultProbeLimit` (50). Widen for callers that need a broader
    ///     recency window — the dream associate step and benchmark protocol v2
    ///     are the expected non-default users.
    ///   - edgeChecker: Optional async closure that returns `true` when
    ///     a persisted (non-tombstoned) association already exists between
    ///     the two drawer IDs in either direction.
    ///     When non-nil, the pass skips pairs that already have an edge,
    ///     avoiding redundant frame emissions on every fire. Correctness
    ///     is preserved even when `nil` — the DB-level INSERT-OR-IGNORE in
    ///     `addAssociation` is the primary guard; this check reduces churn.
    public static func spec(
        vectorStore: VectorStore,
        modelID: String,
        proximityThreshold: Int = defaultProximityThreshold,
        probeLimit: Int = defaultProbeLimit,
        corpus: CorpusContentEngine? = nil,
        corpusIndexState: CorpusIndexStateStore? = nil,
        edgeChecker: AssociationEdgeChecker? = nil
    ) -> SignalSpec {
        SignalSpec(
            name: signalName,
            trigger: .interval(seconds: defaultCadenceSeconds),
            freshnessTarget: defaultCadenceSeconds * 2,
            concurrencyPolicy: .single,
            emit: { context in
                await proximityPass(
                    vectorStore: vectorStore,
                    modelID: modelID,
                    proximityThreshold: proximityThreshold,
                    probeLimit: probeLimit,
                    corpus: corpus,
                    live: LiveContentFilter(indexState: corpusIndexState),
                    edgeChecker: edgeChecker,
                    context: context)
            })
    }
}
