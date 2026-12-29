// recall_plan.rs — the PLAN stage of the union-best recall (RECALL-PLAN-01).
//
// Plan, fetch, compute, select. The plan decides, before any read, which
// signals the request's technique needs: which lanes PROPOSE candidates and to
// what depth, which columns are FILLED for every pool row, how much of the
// pool the cross column scores, and which rows need their body read. The
// fetch stage (recall_fetch.rs) reads exactly those cells, once each, into one
// `RecallFetched`; the compute stage builds the rows from it; the Ranker
// selects.
//
// A TECHNIQUE is a formula under its resolved parameters plus the lanes it
// proposes from. One request carries one technique; under the developer
// signal log it carries every formula of the library, and the needs table is
// the union of their cells. The cell rules: the frame scan proposes only
// without a question and runs under one only to supply a named scope; the
// lexical, Hamming, dense and cold-path columns are filled for every row
// (normalised over the pool and printed on every hit); span is filled pool-wide
// only when the formula, the log, the `MatrixAware` budget or the cross column
// reads it; ratings for `Weighted` and under the log.

mod body_rows;
mod by_door_formula;
mod cross_scope;
mod door_index;
mod graph_expansion_per_source_cap;
mod graph_expansion_total_cap;
mod parse_by_door_word;
mod plan_inputs;
mod recall_fetch_key;
mod recall_fetch_plan;
mod recall_formula_by_door_meta_key;
mod recall_needs;
mod recall_pool_ceiling;
mod recall_signal;
mod recall_technique;
mod reserved_by_door_nibble;

pub use body_rows::BodyRows;
pub use by_door_formula::by_door_formula;
pub use cross_scope::CrossScope;
pub use door_index::door_index;
pub use graph_expansion_per_source_cap::GRAPH_EXPANSION_PER_SOURCE_CAP;
pub use graph_expansion_total_cap::GRAPH_EXPANSION_TOTAL_CAP;
pub use parse_by_door_word::parse_by_door_word;
pub use plan_inputs::PlanInputs;
pub use recall_fetch_key::RecallFetchKey;
pub use recall_fetch_plan::RecallFetchPlan;
pub use recall_formula_by_door_meta_key::RECALL_FORMULA_BY_DOOR_META_KEY;
pub use recall_needs::RecallNeeds;
pub use recall_pool_ceiling::RECALL_POOL_CEILING;
pub use recall_signal::RecallSignal;
pub use recall_technique::RecallTechnique;
pub use reserved_by_door_nibble::ReservedByDoorNibble;
