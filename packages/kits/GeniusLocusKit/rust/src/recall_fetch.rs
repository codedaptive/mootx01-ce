// recall_fetch.rs — the FETCH stage of the union-best recall (RECALL-PLAN-01).
//
// Every read the plan's cells name, made once, into one `RecallFetched`; the
// compute stage (`EstateCoordinator::recall_union_best`) builds the rows from
// it. What this stage reads, in order, once each:
//   1. the frame scan, when the plan proposes from it (no question) or a named
//      scope needs it (the lexical lane's scope under a question);
//   2. the lexical lane at the plan's BM25 depth (`LEXICAL_DEPTH` outside tests);
//   3. the query engram and the Hamming lane, then the structural fingerprint
//      lane (4× frontier_k, the Shape's binary metric), both without
//      CorpusKit-tombstoned content (`LiveContentFilter`);
//   4. the query embedded once per dense signal, the dense nearest lane with
//      those embeddings, the farthest lane for anti-similar signals;
//   5. the tunnel expansion (one batched tunnel read);
//   6. the pool: every lane's distinct proposals before the caps (spec "Pool
//      ceiling"), loaded once through the frame without their bodies
//      (`Structured`); the load decides admissibility before the lanes are
//      ranked; then the content tie-break (the bodies of the tied rows only,
//      through the frame at `Full`) and the caps. The MMR view and the
//      returned rows read their bodies late, in the compute stage;
//   7. the fills: every unlisted row's engram in one batched read, every
//      unlisted row's dense payload in one batched read per signal, the span
//      rows of every pool row in one read, the ratings, the chest-diversity
//      preference.
// The lane arithmetic that decides the rows (the dense consensus fold, the
// admissibility filter, the content tie-break sort, the caps) runs here
// because the rows depend on it.

mod binary_lane_nearest;
mod fetch_delta;
mod fetch_dense_lane;
mod fetch_seams;
mod fetch_span_rows;
mod recall_fetch_cache;
mod recall_fetched;
mod recall_read_counts;
mod run;
mod scoped_binary_nearest;

pub use fetch_delta::fetch_delta;
pub use fetch_seams::FetchSeams;
pub use fetch_span_rows::fetch_span_rows;
pub use recall_fetch_cache::RecallFetchCache;
pub use recall_fetched::RecallFetched;
pub use recall_read_counts::RecallReadCounts;
pub use run::run;
pub use scoped_binary_nearest::scoped_binary_nearest;
