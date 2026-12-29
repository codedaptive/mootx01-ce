// brain/signals/vector_similarity/vector_similarity_signal.rs — the
// vector-similarity signal, its constants and its spec factory.

use std::sync::Arc;
use std::time::Duration;

use corpus_kit::{CorpusContentEngine, CorpusIndexStateStore};
use synapsekit::VectorStore;

use super::AssociationEdgeChecker;
use crate::brain::scheduler::api::*;
use crate::live_content_filter::LiveContentFilter;

/// Vector-similarity standing signal: scans the estate's `VectorStore` on
/// each fire and emits one `Associate` frame per drawer pair whose
/// vectors fall within the proximity threshold, plus a scan-summary
/// diagnostic.
///
/// The pass reads CorpusKit's tombstones through the index state handed to
/// `spec`: a tombstoned drawer drops out of the probe sample and out of every
/// neighbour list, so no emitted frame names it. Without an index state the
/// pass filters nothing.
pub struct VectorSimilaritySignal;

impl VectorSimilaritySignal {
    /// Default cadence in seconds.
    pub const DEFAULT_CADENCE_SECONDS: u64 = 3_600;

    /// Stable name surfaced in `SignalReport.name`.
    pub const SIGNAL_NAME: &'static str = "vector-similarity";

    /// Maximum Hamming distance (0-256) for a proximity candidate.
    /// 64 = 25% of 256 bits.
    pub const DEFAULT_PROXIMITY_THRESHOLD: i32 = 64;

    /// Default number of item IDs sampled per pass from the VectorStore.
    /// Bounds the scan to O(N·K) comparisons per fire: 50 probes ×
    /// 5 neighbours = 250 distance comparisons. Callers that need a
    /// wider or narrower window pass an explicit `probe_limit` to
    /// `spec(...)`.
    pub const DEFAULT_PROBE_LIMIT: usize = 50;

    /// Neighbours requested per probe via find_nearest. Shared constant
    /// used by `proximity_scan_candidates` and `associate_sweep`.
    pub(crate) const NEIGHBOURS_PER_PROBE: usize = 5;

    /// Build the production VectorSimilaritySignal spec.
    ///
    /// The VectorStore is captured by the emit closure (via `Arc`) and
    /// queried via `recent_item_ids` + `get_vector` + `find_nearest` on
    /// each pass. An empty store produces zero candidate pairs
    /// and emits only a scan-summary diagnostic.
    ///
    /// - `vector_store`: the estate's `VectorStore`, wrapped in `Arc` so
    ///   the closure can hold it across the scheduler's lifetime.
    /// - `model_id`: the embedding model whose stored vectors are scanned
    ///   on the drawer-keyed lane.
    /// - `proximity_threshold`: max Hamming distance (0-256) for a pair to
    ///   qualify as an association candidate. Default 64.
    /// - `probe_limit`: maximum number of item IDs sampled from the
    ///   VectorStore on each pass via `recent_item_ids`. Use
    ///   `DEFAULT_PROBE_LIMIT` (50) to keep resident behavior unchanged.
    ///   Widen for callers that need a broader recency window — the dream
    ///   associate step and benchmark protocol v2 are the expected
    ///   non-default users. The probe window is one-sided: probes are
    ///   recency-sampled (newest first), while neighbors search the whole
    ///   estate; two dormant old items never pair unless one was probed
    ///   while recent — this is the limitation widening `probe_limit`
    ///   relieves.
    /// - `corpus`: the estate's `Corpus`, when one is registered. Enables
    ///   the corpus lane — drawer-keyed rows under the corpus's own model
    ///   ID, the row population production estates actually hold. `None`
    ///   scans only the caller's `model_id` lane, which is correct for tests
    ///   that plant vectors under that model.
    /// - `index_state`: the index state of that Corpus, when one is
    ///   registered (`EstateCoordinator::corpus_index_state_for`). Each pass
    ///   drops the content CorpusKit has tombstoned from its probe sample
    ///   and from every neighbour list (`LiveContentFilter`). `None` filters
    ///   nothing. A failed probe-side read reports one
    ///   `vector_similarity.scan.summary` diagnostic and emits no frame; a
    ///   failed neighbour-side read empties only that probe's lookup in that
    ///   lane, without a diagnostic, and the pass's other lookups still
    ///   yield pairs.
    /// - `edge_checker`: optional pre-emission filter. When `Some`, each
    ///   candidate pair is tested with `checker(a, b)` before an
    ///   `Associate` frame is emitted; pairs that already have a persisted
    ///   active edge are suppressed. Fail-open: a checker that returns
    ///   `false` on error is safe because the DB-level uniqueness
    ///   constraint (LocusKit v10) still blocks duplicate
    ///   persistence. `None` is the default — the uniqueness constraint
    ///   alone is sufficient correctness; the checker is an optimization
    ///   that avoids churning frames when the neighbourhood is stable.
    pub fn spec(
        vector_store: Arc<VectorStore>,
        model_id: String,
        proximity_threshold: i32,
        probe_limit: usize,
        corpus: Option<Arc<CorpusContentEngine>>,
        index_state: Option<Arc<CorpusIndexStateStore>>,
        edge_checker: Option<AssociationEdgeChecker>,
    ) -> SignalSpec {
        let live = LiveContentFilter::new(index_state);
        SignalSpec {
            name: Self::SIGNAL_NAME.to_string(),
            trigger: SignalTrigger::Interval {
                seconds: Duration::from_secs(Self::DEFAULT_CADENCE_SECONDS),
            },
            resource_cost: ResourceCostEstimate::ZERO,
            freshness_target: Duration::from_secs(Self::DEFAULT_CADENCE_SECONDS * 2),
            concurrency_policy: ConcurrencyPolicy::Single,
            emit: Arc::new(move |context: &SignalContext| {
                Self::proximity_pass(
                    &vector_store,
                    &model_id,
                    proximity_threshold,
                    probe_limit,
                    corpus.as_deref(),
                    &live,
                    edge_checker.as_deref(),
                    context,
                )
            }),
        }
    }
}
