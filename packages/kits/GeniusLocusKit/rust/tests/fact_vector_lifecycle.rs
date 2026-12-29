// fact_vector_lifecycle.rs
//
// A kg-fact's two span vectors over its life (`fact_vectors.rs`): filed owed
// or paid inline, paid by the span-encode duty, deleted on retirement (by
// `withdraw_kg_fact`, or by the duty's sweep when a retirement could not
// reach the vector store, including after an encoder switch), and owed again
// after an encoder activation. The duty's fact batch moves past a fact that
// keeps failing, its retired-fact sweep moves past a holder whose delete
// keeps failing, a holder whose encoder lanes cannot be read (registry
// unreadable, or no lane known) keeps its rows and its bit 14, and the paged
// reindex fact pass reads every owed fact. The
// `facts.vectors` drain lane reports the debt. Plus the two edges of
// `facts_nearest` that need an encoder: a `Text` probe is encoded with
// `encode_query`, and without an encoder a `Text` probe reads nothing, and
// the lexical read's whole-fact fallback, and a fact retired between the
// debt read and the write leaves no rows. Twin of Swift
// `FactVectorLifecycleTests`.

mod debt_passes;
mod deferral;
mod filing;
mod gate_held_sweep;
mod nearest;
mod registry_holders;
mod retirement;
mod stale_handle;
mod stuck_holder;
mod support;
