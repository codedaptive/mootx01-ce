// distilled_recall.rs: distilled-payload recall recipe.
//
// `moot_recall_distilled` is exact-search geometry over originals, with
// read-time compression of the hits. It runs the same recall request as
// `moot_memory_search` (unionBest, matrixAware fusion, query text), with the
// hydration selector pinned to full source for read-time compression. Ranking
// matches exact search by construction; only the payloads differ. Every row
// renders inline via ContextDistillLib, with no stored-distillation sweep.
// Learned compression uses the caller's preservation policy on provider failure.
//
// Each match also carries `original_token_count`. The recipe does not sum the
// pair. The ARIA v2 surface applies `DistilledSavings` over the rows it emits,
// after its row cap and privacy projection (SPEC § 4.5, inline distilled
// recall).
//
// Origin discipline (B-10a): the recipe request stays INTERNAL. Only the ARIA
// boundary marks requests external.
//
// Layer discipline B-1/B-2: one coordinator recall call. Read-only.

mod classify_distilled_discrimination;
mod distilled_discrimination_level;
mod distilled_match;
mod distilled_recall_input;
mod distilled_recall_output;
mod run_distilled_recall;
mod run_distilled_recall_with_compression;

pub use classify_distilled_discrimination::classify_distilled_discrimination;
pub use distilled_discrimination_level::DistilledDiscriminationLevel;
pub use distilled_match::DistilledMatch;
pub use distilled_recall_input::DistilledRecallInput;
pub use distilled_recall_output::DistilledRecallOutput;
pub use run_distilled_recall::run_distilled_recall;
pub use run_distilled_recall_with_compression::run_distilled_recall_with_compression;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
